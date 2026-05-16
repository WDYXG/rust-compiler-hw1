// src/parser.rs
use std::collections::HashMap;
use crate::token::Token;
use crate::lexer::Lexer;
use crate::ast::*;

pub struct Parser {
    lexer: Lexer,
    current_token: Token,
    peek_token: Token,
    // 符号表：用于记录当前作用域的变量，判断是否为 mut (加分项)
    symbol_table: HashMap<String, bool>, 
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Self {
        let current_token = lexer.next_token();
        let peek_token = lexer.next_token();
        Parser { 
            lexer, 
            current_token, 
            peek_token,
            symbol_table: HashMap::new()
        }
    }

    fn advance(&mut self) {
        self.current_token = self.peek_token.clone();
        self.peek_token = self.lexer.next_token();
    }

    fn expect_punctuation(&mut self, expected: char) {
        if self.current_token == Token::Punctuation(expected) {
            self.advance();
        } else {
            panic!("语法错误: 期待 '{}', 遇到 {:?}", expected, self.current_token);
        }
    }

    fn parse_type(&mut self) -> Type {
        if self.current_token == Token::Keyword("i32".to_string()) {
            self.advance();
            Type::I32
        } else {
            panic!("语法错误: 期待类型 i32, 遇到 {:?}", self.current_token);
        }
    }

    pub fn parse_program(&mut self) -> Program {
        let mut functions = Vec::new();
        while self.current_token != Token::Eof {
            functions.push(self.parse_function());
        }
        Program { functions }
    }

    fn parse_function(&mut self) -> Function {
        self.symbol_table.clear(); // 新函数，清空旧的符号表

        self.advance(); // 吃掉 fn
        let name = match &self.current_token {
            Token::Identifier(id) => id.clone(),
            _ => panic!("期待函数名"),
        };
        self.advance(); 

        self.expect_punctuation('(');
        let params = self.parse_params();
        
        // 将函数参数登记到符号表
        for p in &params {
            self.symbol_table.insert(p.name.clone(), p.mutability);
        }
        self.expect_punctuation(')');

        let mut ret_ty = None;
        if self.current_token == Token::Operator("->".to_string()) {
            self.advance();
            ret_ty = Some(self.parse_type());
        }

        let body = self.parse_block();

        Function { name, params, ret_ty, body }
    }

    fn parse_params(&mut self) -> Vec<Param> {
        let mut params = Vec::new();
        if self.current_token == Token::Punctuation(')') {
            return params;
        }

        loop {
            let mut mutability = false;
            if self.current_token == Token::Keyword("mut".to_string()) {
                mutability = true;
                self.advance();
            }

            let name = match &self.current_token {
                Token::Identifier(id) => id.clone(),
                _ => panic!("期待参数名"),
            };
            self.advance();

            self.expect_punctuation(':');
            let ty = self.parse_type();

            params.push(Param { mutability, name, ty });

            if self.current_token == Token::Punctuation(',') {
                self.advance();
            } else {
                break;
            }
        }
        params
    }

    fn parse_block(&mut self) -> Vec<Stmt> {
        self.expect_punctuation('{');
        let mut stmts = Vec::new();
        while self.current_token != Token::Punctuation('}') && self.current_token != Token::Eof {
            stmts.push(self.parse_stmt());
        }
        self.expect_punctuation('}');
        stmts
    }

    fn parse_stmt(&mut self) -> Stmt {
        // 1. Let 变量声明
        if self.current_token == Token::Keyword("let".to_string()) {
            self.advance();
            let mut mutability = false;
            if self.current_token == Token::Keyword("mut".to_string()) {
                mutability = true;
                self.advance();
            }
            let name = match &self.current_token {
                Token::Identifier(id) => id.clone(),
                _ => panic!("期待变量名"),
            };
            self.advance();

            let mut ty = None;
            if self.current_token == Token::Punctuation(':') {
                self.advance();
                ty = Some(self.parse_type());
            }

            let mut init = None;
            if self.current_token == Token::Operator("=".to_string()) {
                self.advance();
                init = Some(self.parse_expr());
            }

            self.expect_punctuation(';');
            self.symbol_table.insert(name.clone(), mutability); // 记入符号表
            return Stmt::Let { mutability, name, ty, init };
        } 
        
        // 2. Return 语句
        if self.current_token == Token::Keyword("return".to_string()) {
            self.advance();
            let mut expr = None;
            if self.current_token != Token::Punctuation(';') {
                expr = Some(self.parse_expr());
            }
            self.expect_punctuation(';');
            return Stmt::Return(expr);
        }

        // 3. If / else if / else 语句 (加分项扩展)
        if self.current_token == Token::Keyword("if".to_string()) {
            self.advance();
            let cond = self.parse_expr();
            let then_block = self.parse_block();
            
            let mut else_block = None;
            if self.current_token == Token::Keyword("else".to_string()) {
                self.advance();
                if self.current_token == Token::Keyword("if".to_string()) {
                    let else_if_stmt = self.parse_stmt();
                    else_block = Some(vec![else_if_stmt]); // 将 else if 包装为 block
                } else {
                    else_block = Some(self.parse_block());
                }
            }
            return Stmt::If { cond, then_block, else_block };
        }

        // 4. While 循环
        if self.current_token == Token::Keyword("while".to_string()) {
            self.advance();
            let cond = self.parse_expr();
            let body = self.parse_block();
            return Stmt::While { cond, body };
        }

        // 5. Loop / Break / Continue (加分项扩展)
        if self.current_token == Token::Keyword("loop".to_string()) {
            self.advance();
            let body = self.parse_block();
            return Stmt::Loop { body };
        }
        
        if self.current_token == Token::Keyword("break".to_string()) {
            self.advance();
            self.expect_punctuation(';');
            return Stmt::Break;
        }

        if self.current_token == Token::Keyword("continue".to_string()) {
            self.advance();
            self.expect_punctuation(';');
            return Stmt::Continue;
        }

        // 6. 赋值语句 (包含变量可变性 Semantic Check)
        if let Token::Identifier(id) = &self.current_token {
            if self.peek_token == Token::Operator("=".to_string()) {
                let name = id.clone();

                // 查阅符号表拦截非法修改
                if let Some(&is_mut) = self.symbol_table.get(&name) {
                    if !is_mut {
                        panic!("\n[加分项拦截] 语义错误：试图对不可变变量 '{}' 重新赋值！\n", name);
                    }
                } else {
                    panic!("\n[拦截] 语义错误：变量 '{}' 尚未声明就试图赋值！\n", name);
                }

                self.advance(); 
                self.advance(); 
                let expr = self.parse_expr();
                self.expect_punctuation(';');
                return Stmt::Assign(name, expr);
            }
        }

        // 7. ExprStmt 兜底
        let expr = self.parse_expr();
        self.expect_punctuation(';');
        Stmt::ExprStmt(expr)
    }

    // ================= 表达式优先级处理 (消除左递归) =================
    fn parse_expr(&mut self) -> Expr {
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Expr {
        let mut left = self.parse_term();
        while let Token::Operator(op) = &self.current_token {
            if matches!(op.as_str(), "<" | "<=" | ">" | ">=" | "==" | "!=") {
                let op_clone = op.clone();
                self.advance();
                let right = self.parse_term();
                left = Expr::BinaryOp(Box::new(left), op_clone, Box::new(right));
            } else {
                break;
            }
        }
        left
    }

    fn parse_term(&mut self) -> Expr {
        let mut left = self.parse_factor();
        while let Token::Operator(op) = &self.current_token {
            if matches!(op.as_str(), "+" | "-") {
                let op_clone = op.clone();
                self.advance();
                let right = self.parse_factor();
                left = Expr::BinaryOp(Box::new(left), op_clone, Box::new(right));
            } else {
                break;
            }
        }
        left
    }

    fn parse_factor(&mut self) -> Expr {
        let mut left = self.parse_primary();
        while let Token::Operator(op) = &self.current_token {
            if matches!(op.as_str(), "*" | "/") {
                let op_clone = op.clone();
                self.advance();
                let right = self.parse_primary();
                left = Expr::BinaryOp(Box::new(left), op_clone, Box::new(right));
            } else {
                break;
            }
        }
        left
    }

    fn parse_primary(&mut self) -> Expr {
        match &self.current_token {
            Token::Number(n) => {
                let num = *n;
                self.advance();
                Expr::Num(num)
            },
            Token::Identifier(id) => {
                let name = id.clone();
                self.advance();
                // 支持函数调用解析
                if self.current_token == Token::Punctuation('(') {
                    self.advance();
                    let mut args = Vec::new();
                    if self.current_token != Token::Punctuation(')') {
                        loop {
                            args.push(self.parse_expr());
                            if self.current_token == Token::Punctuation(',') {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect_punctuation(')');
                    Expr::Call(name, args)
                } else {
                    Expr::Id(name)
                }
            },
            Token::Punctuation('(') => {
                self.advance();
                let expr = self.parse_expr();
                self.expect_punctuation(')');
                expr
            },
            _ => panic!("表达式解析错误，遇到: {:?}", self.current_token)
        }
    }
}