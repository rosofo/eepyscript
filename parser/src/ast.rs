use variantly::Variantly;

#[derive(Debug, Clone)]
pub struct Program(pub Vec<Node>);

#[derive(Debug, Clone)]
pub enum Node {
    Statement(Statement),
}

#[derive(Debug, Clone, Variantly, PartialEq)]
pub enum Expr {
    I32(i32),
    Ident(String),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
    Func(Func),
}
#[derive(Debug, Clone, PartialEq)]
pub struct Func(pub Vec<Param>, pub Body);

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Assignment(Assignment),
    Return(Expr),
    Expr(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assignment {
    pub name: String,
    pub expr: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub statements: Vec<Statement>,
}
