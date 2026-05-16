#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Keyword(String),
    Identifier(String),
    Number(i32),
    Operator(String),
    Punctuation(char),
    Eof,
    Illegal(char),
}

pub fn is_keyword(word: &str) -> bool {
    let keywords = [
        "i32", "let", "if", "else", "while", "return", "mut", 
        "fn", "for", "in", "loop", "break", "continue"
    ];
    keywords.contains(&word)
}