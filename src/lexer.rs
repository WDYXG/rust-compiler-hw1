// src/lexer.rs
use crate::token::{is_keyword, Token};

// 词法分析器结构体
pub struct Lexer {
    input: Vec<char>, // 我们把源代码变成字符数组，方便用索引访问
    pos: usize,       // 当前读到了第几个字符（相当于扫描器的指针）
}

impl Lexer {
    // 创建一个新的词法分析器
    pub fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    // 辅助函数1：看一眼当前字符是什么
    fn current(&self) -> Option<char> {
        self.input.get(self.pos).copied()
    }

    // 辅助函数2：看一眼下一个字符是什么（不移动指针，用来判断 ==, ->, .. 等双字符）
    fn peek(&self) -> Option<char> {
        self.input.get(self.pos + 1).copied()
    }

    // 辅助函数3：指针往前走一步
    fn advance(&mut self) {
        self.pos += 1;
    }

    // 辅助函数4：跳过空格、回车和换行
    fn skip_whitespace(&mut self) {
        while let Some(c) = self.current() {
            if c.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    // 核心函数：每次调用，吐出一个 Token
    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace(); // 每次读单词前，先跳过无用的空格

        let c = match self.current() {
            Some(ch) => ch,
            None => return Token::Eof, // 读完了，返回结束符
        };

        // 状态 1：处理标识符和关键字 (字母或下划线开头)
        // 这完美解决了 PPT 第 17 页的 "if123" 要求：贪心匹配（一直读到不是字母或数字为止）
        if c.is_alphabetic() || c == '_' {
            let mut word = String::new();
            while let Some(ch) = self.current() {
                // 只要是字母、数字或下划线，就一直拼接
                if ch.is_alphanumeric() || ch == '_' {
                    word.push(ch);
                    self.advance();
                } else {
                    break; // 碰到符号或空格，截断
                }
            }
            // 查字典，看看是保留字还是普通变量名
            if is_keyword(&word) {
                return Token::Keyword(word);
            } else {
                return Token::Identifier(word);
            }
        }

        // 状态 2：处理数字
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
            let num = num_str.parse::<i32>().unwrap(); // 字符串转为 i32 整数
            return Token::Number(num);
        }

        // 状态 3：处理符号（重点处理两个字符组合的符号，如 ==, ->, .. 等）
        // 这里为了演示，先写一部分，后续你可以自己补全如 !=, >= 等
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
            '.' => {
                if self.peek() == Some('.') {
                    self.advance(); self.advance();
                    Token::Operator("..".to_string())
                } else {
                    self.advance();
                    Token::Punctuation('.')
                }
            },
            // 单字符界符或算符
            '+' | '*' | '/' | '<' | '>' | '&' => {
                self.advance();
                Token::Operator(c.to_string())
            },
            ';' | ':' | ',' | '(' | ')' | '{' | '}' | '[' | ']' => {
                self.advance();
                Token::Punctuation(c)
            },
            // 如果遇到不认识的字符
            _ => {
                self.advance();
                Token::Illegal(c)
            }
        };

        token
    }
}