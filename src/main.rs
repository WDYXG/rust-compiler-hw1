// src/main.rs
mod token;
mod lexer; // 引入我们新写的模块

use lexer::Lexer;
use token::Token;

fn main() {
    println!("=== 同济大学 编译原理大作业1 - 词法分析测试 ===");

    // 这是你要扫描的“源代码”
    let source_code = "
        let if123 = 10;
        if=123
        fn my_func() -> i32 { }
    ";

    println!("正在分析源码:\n{}", source_code);
    println!("--------------------------------");

    // 初始化词法分析器
    let mut lexer = Lexer::new(source_code);

    // 不断获取下一个 Token，直到遇到 Eof
    loop {
        let token = lexer.next_token();
        println!("{:?}", token); // 打印出来的 Token
        
        if token == Token::Eof {
            break;
        }
    }
}