#[cfg(windows)]
fn main() {
    // 获取当前的编译目标操作系统
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    // 只有在 Windows 平台下，才编译 Windows 图标资源
    if target_os == "windows" {
        let mut res = winres::WindowsResource::new();

        // 在这里设置你想显示的各种属性
        res.set("FileDescription", "刘子铜飞机大战"); // 文件说明
        res.set("ProductName", "刘子铜飞机大战"); // 产品名称
        res.set("OriginalFilename", "plane_shooter.exe");
        res.set("LegalCopyright", "Copyright (C) 2026 Heob8r"); // 版权

        // 💡 额外福利：如果你想给 exe 加个图标，只需把 .ico 文件放在项目根目录，然后取消下面这行的注释
        res.set_icon("icon.ico");

        // 编译并将资源附加到 exe
        res.compile().unwrap();
    }
}

// #[cfg(not(windows))]
// fn main() {
//     // 非 Windows 系统不执行此操作
// }
