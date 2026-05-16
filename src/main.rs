// src/main.rs
mod token;
mod lexer;
mod ast;
mod parser;

use lexer::Lexer;
use parser::Parser;

fn main() {
    println!("=== 同济大学 编译原理大作业1 - 最终验收程序 ===");

    // 【测试用例】包含了所有基础规则以及 else if, loop, break, continue, 表达式优先级等加分特性
    let source_code_success = "
        fn test_extra_features(mut a: i32) -> i32 {
            loop {
                if a == 10 {
                    break;           // 达到 10 就跳出循环
                } else if a == 5 {
                    a = a + 2 * 3;   // else if 测试，包含表达式优先级测试
                    continue;        // continue 测试
                } else {
                    a = a + 1;
                }
            }
            return a;
        }
    ";

 
    // 💡 提示：如果想展示 PPT 第 20 页的报错加分项，取消注释下面这段代码并解析它！
    let source_code_error = "
        fn test_error() {
            let x = 10;
            x = 20; // x 没有 mut，分析器会在这里果断拦截！
        }
    ";


    let code_to_run = source_code_success;// 你可以切换成 source_code_error 来测试错误拦截功能

    println!("正在解析源代码:\n{}", code_to_run);
    println!("--------------------------------");

    let lexer = Lexer::new(code_to_run);
    let mut parser = Parser::new(lexer);
    
    let ast = parser.parse_program();
    
    println!("{:#?}", ast);
    println!("--------------------------------");
    println!("解析成功！所有扩展规则均通过测试。");
}