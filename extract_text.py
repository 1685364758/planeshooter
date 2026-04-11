import os
import re

def extract_game_texts():
    # 匹配 Rust 字符串字面量的正则表达式
    string_pattern = re.compile(r'"((?:\\.|[^"\\])*)"')
    
    unique_chars = set()
    src_dir = 'src'
    
    if not os.path.exists(src_dir):
        print(f"错误: 未找到 {src_dir} 目录")
        return

    # 遍历 src 目录下的所有 .rs 文件
    for root, dirs, files in os.walk(src_dir):
        for file in files:
            if file.endswith('.rs'):
                file_path = os.path.join(root, file)
                try:
                    with open(file_path, 'r', encoding='utf-8') as f:
                        content = f.read()
                        # 查找所有匹配的字符串
                        matches = string_pattern.findall(content)
                        for text in matches:
                            # 将提取到的字符串中的每个字符加入集合（去重）
                            for char in text:
                                # 排除换行符、制表符等干扰字符
                                if char not in ['\n', '\r', '\t']:
                                    unique_chars.add(char)
                except Exception as e:
                    print(f"读取文件 {file_path} 时出错: {e}")

    # 将字符排序并转换为单行字符串
    result_text = "".join(sorted(list(unique_chars)))
    
    # 写入结果文件
    output_file = './_font/游戏文本.txt'
    with open(output_file, 'w', encoding='utf-8') as f:
        f.write(result_text)
    
    print(f"成功提取 {len(result_text)} 个唯一字符到 {output_file}")

if __name__ == "__main__":
    extract_game_texts()
