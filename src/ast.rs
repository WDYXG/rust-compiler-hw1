// src/ast.rs

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    I32,
}

#[derive(Debug)]
pub enum Expr {
    Num(i32),
    Id(String),
    BinaryOp(Box<Expr>, String, Box<Expr>), // 二元表达式 (消除了左递归)
    Call(String, Vec<Expr>),                // 函数调用
}

#[derive(Debug)]
pub enum Stmt {
    Let { 
        mutability: bool,
        name: String,
        ty: Option<Type>,
        init: Option<Expr>
    },
    Assign(String, Expr),
    ExprStmt(Expr),
    Return(Option<Expr>),
    If {
        cond: Expr,
        then_block: Vec<Stmt>,
        else_block: Option<Vec<Stmt>>, // 支持嵌套 If 实现 else if
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    // ==== 加分项：扩展循环控制流 ====
    Loop { 
        body: Vec<Stmt> 
    },
    Break,
    Continue,
}

#[derive(Debug)]
pub struct Param {
    pub mutability: bool,
    pub name: String,
    pub ty: Type,
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
    pub params: Vec<Param>,
    pub ret_ty: Option<Type>,
    pub body: Vec<Stmt>,
}

#[derive(Debug)]
pub struct Program {
    pub functions: Vec<Function>,
}