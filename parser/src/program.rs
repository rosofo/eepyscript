use crate::grammar::*;
use chumsky::{
    IterParser, Parser,
    prelude::{choice, just},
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
        .map(|stmt| Node::Statement(stmt))
        .or(expr()
            .then_ignore(just(TokenType::Semicolon))
            .map(|expr| Node::Expr(expr)))
        .repeated()
        .collect()
        .map(|nodes| Program(nodes))
}
