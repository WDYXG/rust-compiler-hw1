// src/lexer.rs
use crate::token::{is_keyword, Token};

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    fn current(&self) -> Option<char> {
        self.input.get(self.pos).copied()
    }

    fn peek(&self) -> Option<char> {
        self.input.get(self.pos + 1).copied()
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    // 【核心升级】：完美跳过空格、换行、单行注释 // 和多行注释 /* */
    fn skip_whitespace_and_comments(&mut self) {
        loop {
            if let Some(c) = self.current() {
                if c.is_whitespace() {
                    // 1. 跳过普通的空格、回车、换行
                    self.advance();
                } else if c == '/' && self.peek() == Some('/') {
                    // 2. 跳过单行注释 //
                    while let Some(ch) = self.current() {
                        if ch == '\n' {
                            self.advance(); // 吃掉换行符，单行注释结束
                            break;
                        }
                        self.advance();
                    }
                } else if c == '/' && self.peek() == Some('*') {
                    // 3. 跳过多行注释 /* */
                    self.advance(); // 吃掉 '/'
                    self.advance(); // 吃掉 '*'
                    while let Some(ch) = self.current() {
                        if ch == '*' && self.peek() == Some('/') {
                            self.advance(); // 吃掉 '*'
                            self.advance(); // 吃掉 '/'
                            break; // 多行注释结束
                        }
                        self.advance();
                    }
                } else {
                    // 既不是空格也不是注释，说明遇到真正有用的代码了，跳出循环
                    break; 
                }
            } else {
                break; // 到达文件末尾
            }
        }
    }

    pub fn next_token(&mut self) -> Token {
        // 调用增强版的过滤函数
        self.skip_whitespace_and_comments();

        let c = match self.current() {
            Some(ch) => ch,
            None => return Token::Eof,
        };

        // 解析标识符或关键字 (贪心匹配)
        if c.is_alphabetic() || c == '_' {
            let mut word = String::new();
            while let Some(ch) = self.current() {
                if ch.is_alphanumeric() || ch == '_' {
                    word.push(ch);
                    self.advance();
                } else {
                    break;
                }
            }
            if is_keyword(&word) {
                return Token::Keyword(word);
            } else {
                return Token::Identifier(word);
            }
        }

        // 解析数字
        if c.is_ascii_digit() {
            let mut num_str = String::new();
            while let Some(ch) = self.current() {
                if ch.is_ascii_digit() {
                    num_str.push(ch);
                    self.advance();
                } else {
                    break;
                }
            }
            let num = num_str.parse::<i32>().unwrap();
            return Token::Number(num);
        }

        // 解析符号 (包含双字符符号如 ==, ->, !=, <=, >=, ..)
        let token = match c {
            '=' => {
                if self.peek() == Some('=') {
                    self.advance(); self.advance();
                    Token::Operator("==".to_string())
                } else {
                    self.advance();
                    Token::Operator("=".to_string())
                }
            },
            '-' => {
                if self.peek() == Some('>') {
                    self.advance(); self.advance();
                    Token::Operator("->".to_string())
                } else {
                    self.advance();
                    Token::Operator("-".to_string())
                }
            },
            '!' => {
                if self.peek() == Some('=') {
                    self.advance(); self.advance();
                    Token::Operator("!=".to_string())
                } else {
                    self.advance();
                    Token::Illegal('!')
                }
            },
            '>' => {
                if self.peek() == Some('=') {
                    self.advance(); self.advance();
                    Token::Operator(">=".to_string())
                } else {
                    self.advance();
                    Token::Operator(">".to_string())
                }
            },
            '<' => {
                if self.peek() == Some('=') {
                    self.advance(); self.advance();
                    Token::Operator("<=".to_string())
                } else {
                    self.advance();
                    Token::Operator("<".to_string())
                }
            },
            '.' => {
                if self.peek() == Some('.') {
                    self.advance(); self.advance();
                    Token::Operator("..".to_string())
                } else {
                    self.advance();
                    Token::Punctuation('.')
                }
            },
            '+' | '*' | '/' | '&' => {
                self.advance();
                Token::Operator(c.to_string())
            },
            ';' | ':' | ',' | '(' | ')' | '{' | '}' | '[' | ']' => {
                self.advance();
                Token::Punctuation(c)
            },
            '#' => {
                // 对应 PPT 第 4 页：结束符 #
                self.advance();
                Token::Eof 
            },
            _ => {
                self.advance();
                Token::Illegal(c)
            }
        };

        token
    }
}