use std::ops::{Deref, DerefMut};

use chumsky::{container::Container, span::SimpleSpan};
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
        &self.node == &other.node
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
    Add(Box<AST<Expr>>, Box<AST<Expr>>),
    Sub(Box<AST<Expr>>, Box<AST<Expr>>),
    Mul(Box<AST<Expr>>, Box<AST<Expr>>),
    Div(Box<AST<Expr>>, Box<AST<Expr>>),
    Call(Box<AST<Expr>>, Vec<AST<Expr>>),
    Lt(Box<AST<Expr>>, Box<AST<Expr>>),
    Le(Box<AST<Expr>>, Box<AST<Expr>>),
    Ne(Box<AST<Expr>>, Box<AST<Expr>>),
    Eq(Box<AST<Expr>>, Box<AST<Expr>>),
    Gt(Box<AST<Expr>>, Box<AST<Expr>>),
    Ge(Box<AST<Expr>>, Box<AST<Expr>>),
    Func(AST<Func>),
}
#[derive(Debug, Clone, PartialEq)]
pub struct Func(pub AST<Vec<Param>>, pub AST<Body>);

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    LetAssignment(AST<Assignment>),
    Assignment(AST<Assignment>),
    Return(AST<Expr>),
    Expr(AST<Expr>),
    If(AST<If>),
    While(AST<While>),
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
