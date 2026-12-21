use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    generate_font_data();
    build_windows_resources();
}

fn generate_font_data() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let hex_path = manifest_dir.join("unifont.hex");
    let src_dir = manifest_dir.join("src");

    println!("cargo:rerun-if-changed={}", hex_path.display());
    println!("cargo:rerun-if-changed={}", src_dir.display());

    let mut source_files = Vec::new();
    collect_rs_files(&src_dir, &mut source_files);
    source_files.sort();

    // 始终包含可打印 ASCII，覆盖 format! 生成的数字、标点、百分号等字符。
    let mut used_chars: BTreeSet<char> = (0x20u8..=0x7E).map(char::from).collect();

    for path in &source_files {
        println!("cargo:rerun-if-changed={}", path.display());
        let source = fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("failed to read {}: {}", path.display(), e));
        collect_string_chars(&source, &mut used_chars);
    }

    used_chars.retain(|c| !c.is_control());

    let hex_text = fs::read_to_string(&hex_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {}", hex_path.display(), e));
    let wanted: HashSet<u32> = used_chars.iter().map(|&c| c as u32).collect();
    let mut glyphs: BTreeMap<u32, (u8, Vec<u8>)> = BTreeMap::new();

    for (line_no, line) in hex_text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (cp_hex, bitmap_hex) = line
            .split_once(':')
            .unwrap_or_else(|| panic!("invalid unifont.hex line {}: {}", line_no + 1, line));
        let codepoint = u32::from_str_radix(cp_hex, 16).unwrap_or_else(|e| {
            panic!(
                "invalid codepoint on unifont.hex line {}: {} ({})",
                line_no + 1,
                cp_hex,
                e
            )
        });
        if !wanted.contains(&codepoint) {
            continue;
        }
        let width = match bitmap_hex.len() {
            32 => 8u8,
            64 => 16u8,
            other => panic!(
                "unsupported bitmap length {} on unifont.hex line {} (glyph U+{:04X})",
                other,
                line_no + 1,
                codepoint
            ),
        };
        let bitmap = decode_hex(bitmap_hex).unwrap_or_else(|e| {
            panic!("invalid bitmap on unifont.hex line {}: {}", line_no + 1, e)
        });
        glyphs.insert(codepoint, (width, bitmap));
    }

    let missing: Vec<String> = used_chars
        .iter()
        .filter(|c| !glyphs.contains_key(&(**c as u32)))
        .map(|c| format!("'{}' (U+{:04X})", c, *c as u32))
        .collect();
    if !missing.is_empty() {
        panic!(
            "unifont.hex 缺少以下源码字符串使用的字符（共 {} 个）: {}",
            missing.len(),
            missing.join(", ")
        );
    }

    let mut data = Vec::new();
    data.extend_from_slice(b"UF16");
    data.extend_from_slice(&(glyphs.len() as u32).to_le_bytes());
    for (codepoint, (width, bitmap)) in &glyphs {
        data.extend_from_slice(&codepoint.to_le_bytes());
        data.push(*width);
        data.extend_from_slice(bitmap);
    }

    let out_path = out_dir.join("unifont_ui.bin");
    fs::write(&out_path, &data)
        .unwrap_or_else(|e| panic!("failed to write {}: {}", out_path.display(), e));
}

fn collect_rs_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("failed to read directory {}: {}", dir.display(), e));
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_rs_files(&path, files);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            files.push(path);
        }
    }
}

fn decode_hex(s: &str) -> Result<Vec<u8>, String> {
    let bytes = s.as_bytes();
    if bytes.len() % 2 != 0 {
        return Err("odd number of hex digits".to_string());
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        let hi = hex_value(pair[0])?;
        let lo = hex_value(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hex_value(b: u8) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(format!("invalid hex digit '{}'", b as char)),
    }
}

/// 从 Rust 源码中提取字符串字面量内的字符，跳过注释和字符字面量。
fn collect_string_chars(source: &str, out: &mut BTreeSet<char>) {
    let s: Vec<char> = source.chars().collect();
    let len = s.len();
    let mut i = 0;

    while i < len {
        let c = s[i];

        // 注释
        if c == '/' && i + 1 < len {
            if s[i + 1] == '/' {
                i += 2;
                while i < len && s[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            if s[i + 1] == '*' {
                i += 2;
                let mut depth = 1usize;
                while i < len && depth > 0 {
                    if s[i] == '/' && i + 1 < len && s[i + 1] == '*' {
                        depth += 1;
                        i += 2;
                    } else if s[i] == '*' && i + 1 < len && s[i + 1] == '/' {
                        depth -= 1;
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                continue;
            }
        }

        // 原始字符串：r"..."、r#"..."#、br"..."、cr"..."
        if let Some((content_start, hashes)) = raw_string_start(&s, i) {
            i = content_start;
            while i < len {
                if s[i] == '"' {
                    let mut k = i + 1;
                    let mut count = 0;
                    while count < hashes && k < len && s[k] == '#' {
                        count += 1;
                        k += 1;
                    }
                    if count == hashes {
                        i = k;
                        break;
                    }
                }
                out.insert(s[i]);
                i += 1;
            }
            continue;
        }

        // 普通字符串，以及 b"..." / c"..." 前缀
        let string_start = if c == '"' {
            Some(i)
        } else if (c == 'b' || c == 'c') && i + 1 < len && s[i + 1] == '"' {
            Some(i + 1)
        } else {
            None
        };
        if let Some(quote_pos) = string_start {
            i = quote_pos + 1;
            while i < len {
                let ch = s[i];
                if ch == '\\' {
                    i += 1;
                    if i >= len {
                        break;
                    }
                    match s[i] {
                        'n' => {
                            out.insert('\n');
                            i += 1;
                        }
                        'r' => {
                            out.insert('\r');
                            i += 1;
                        }
                        't' => {
                            out.insert('\t');
                            i += 1;
                        }
                        '0' => {
                            out.insert('\0');
                            i += 1;
                        }
                        '\\' | '\'' | '"' => {
                            out.insert(s[i]);
                            i += 1;
                        }
                        '\n' => {
                            i += 1;
                            while i < len && matches!(s[i], ' ' | '\t' | '\n' | '\r') {
                                i += 1;
                            }
                        }
                        'x' if i + 2 < len => {
                            let hi = s[i + 1].to_digit(16);
                            let lo = s[i + 2].to_digit(16);
                            if let (Some(hi), Some(lo)) = (hi, lo) {
                                if let Some(c) = char::from_u32(hi * 16 + lo) {
                                    out.insert(c);
                                }
                                i += 3;
                            } else {
                                i += 1;
                            }
                        }
                        'u' if i + 1 < len && s[i + 1] == '{' => {
                            let mut j = i + 2;
                            let mut value = 0u32;
                            while j < len && s[j] != '}' {
                                if let Some(d) = s[j].to_digit(16) {
                                    value = value.saturating_mul(16).saturating_add(d);
                                }
                                j += 1;
                            }
                            if j < len {
                                if let Some(c) = char::from_u32(value) {
                                    out.insert(c);
                                }
                                i = j + 1;
                            } else {
                                i = len;
                            }
                        }
                        other => {
                            out.insert(other);
                            i += 1;
                        }
                    }
                } else if ch == '"' {
                    i += 1;
                    break;
                } else {
                    out.insert(ch);
                    i += 1;
                }
            }
            continue;
        }

        // 字符字面量（如 'a'、'\n'、'\u{1F600}'），跳过；生命周期只跳过单引号本身
        if c == '\'' {
            if i + 1 < len && s[i + 1] == '\\' {
                i += 2;
                if i < len {
                    i += 1; // 被转义的字符本体
                }
                while i < len && s[i] != '\'' {
                    i += 1;
                }
                if i < len {
                    i += 1;
                }
                continue;
            }
            if i + 2 < len && s[i + 2] == '\'' {
                i += 3;
                continue;
            }
            i += 1;
            continue;
        }

        i += 1;
    }
}

/// 若 i 处是原始字符串起始，返回 (内容开始位置, # 数量)。
fn raw_string_start(s: &[char], i: usize) -> Option<(usize, usize)> {
    let r_pos = if s[i] == 'r' {
        i
    } else if (s[i] == 'b' || s[i] == 'c') && i + 1 < s.len() && s[i + 1] == 'r' {
        i + 1
    } else {
        return None;
    };
    let mut j = r_pos + 1;
    let mut hashes = 0;
    while j < s.len() && s[j] == '#' {
        hashes += 1;
        j += 1;
    }
    if j < s.len() && s[j] == '"' {
        Some((j + 1, hashes))
    } else {
        None
    }
}

#[cfg(windows)]
fn build_windows_resources() {
    // 获取当前的编译目标操作系统
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    // 只有在 Windows 平台下，才编译 Windows 图标资源
    if target_os == "windows" {
        let mut res = winres::WindowsResource::new();

        res.set("FileDescription", "刘子铜飞机大战"); // 文件说明
        res.set("ProductName", "刘子铜飞机大战"); // 产品名称
        res.set("OriginalFilename", "plane_shooter.exe");
        res.set("LegalCopyright", "Copyright (C) 2026 Heob8r"); // 版权

        res.set_icon("icon.ico");

        // 编译并将资源附加到 exe
        res.compile().unwrap();
    }
}

#[cfg(not(windows))]
fn build_windows_resources() {}
