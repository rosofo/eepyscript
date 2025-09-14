use std::ops::{Deref, DerefMut};

use chumsky::span::SimpleSpan;
use variantly::Variantly;

#[derive(Debug, Clone)]
pub struct AST<T> {
    pub node: T,
    pub span: SimpleSpan,
}

impl<T> From<(T, SimpleSpan)> for AST<T> {
    fn from(value: (T, SimpleSpan)) -> Self {
        Self {
            node: value.0,
            span: value.1,
        }
    }
}

impl<T: PartialEq> PartialEq for AST<T> {
    fn eq(&self, other: &Self) -> bool {
        self.node == other.node
    }
}

impl<T> Deref for AST<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.node
    }
}
impl<T> DerefMut for AST<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.node
    }
}

#[derive(Debug, Clone)]
pub struct Program(pub Vec<AST<Node>>);

#[derive(Debug, Clone)]
pub enum Node {
    Statement(AST<Statement>),
}

#[derive(Debug, Clone, Variantly, PartialEq)]
pub enum Expr {
    I32(i32),
    Ident(String),
    Bool(bool),
    BinaryOp(AST<BinaryOp>),
    Call(Box<AST<Expr>>, Vec<AST<Expr>>),
    Func(AST<Func>),
    SleepyFunc(AST<SleepyFunc>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct BinaryOp {
    pub op: AST<Op>,
    pub lhs: Box<AST<Expr>>,
    pub rhs: Box<AST<Expr>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Lt,
    Le,
    Ne,
    Eq,
    Gt,
    Ge,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Func {
    pub params: AST<Vec<Param>>,
    pub body: AST<Body>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct SleepyFunc {
    pub params: AST<Vec<Param>>,
    pub dependencies: AST<Vec<AST<Dependency>>>,
    pub body: AST<Body>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Dependency {
    Wakeup(AST<Wakeup>),
}
#[derive(Debug, Clone, PartialEq)]
pub struct Wakeup {
    pub alarm: AST<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    LetAssignment(AST<Assignment>),
    Assignment(AST<Assignment>),
    Return(AST<Expr>),
    Expr(AST<Expr>),
    If(AST<If>),
    While(AST<While>),
    Sleep(Option<AST<Expr>>),
    Alarm(Option<AST<Expr>>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct If(pub AST<Expr>, pub AST<Body>, pub Option<AST<Else>>);

#[derive(Debug, Clone, PartialEq)]
pub struct While {
    pub predicate: AST<Expr>,
    pub body: AST<Body>,
}

#[derive(Debug, Clone, PartialEq, Variantly)]
pub enum Else {
    ElseIf(AST<Expr>, AST<Body>, Option<Box<AST<Else>>>),
    #[variantly(rename = "else_variant")]
    Else(AST<Body>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assignment {
    pub name: AST<String>,
    pub expr: AST<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: AST<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub statements: Vec<AST<Statement>>,
}
