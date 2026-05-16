// src/token.rs

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Keyword(String),      // 关键字：let, fn, if, loop 等
    Identifier(String),   // 标识符：变量名、函数名
    Number(i32),          // 数字常量
    Operator(String),     // 操作符：+, -, *, /, =, ==, -> 等
    Punctuation(char),    // 界符/标点：{, }, (, ), ;, 等
    Eof,                  // 文件结束符
    Illegal(char),        // 非法字符
}

// 判断字符串是否为 Rust 保留关键字
pub fn is_keyword(word: &str) -> bool {
    let keywords = [
        "i32", "let", "if", "else", "while", "return", "mut", 
        "fn", "for", "in", "loop", "break", "continue"
    ];
    keywords.contains(&word)
}