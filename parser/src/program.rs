use crate::grammar::*;
use chumsky::{
    IterParser, Parser,
    prelude::just,
};
use parser_macros::parser;

use crate::{
    ast::{Node, Program},
    expr::expr,
    lexer::TokenType,
    statement::statement,
};

#[parser]
pub fn program() -> Program {
    statement()
        .map(Node::Statement)
        .or(expr()
            .then_ignore(just(TokenType::Semicolon))
            .map(Node::Expr))
        .repeated()
        .collect()
        .map(Program)
}
