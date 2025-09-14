use crate::{grammar::*, util::AstParserExt};
use chumsky::{IterParser, Parser, prelude::just};

use crate::{
    ast::{Node, Program},
    expr::expr,
    lexer::TokenType,
    statement::statement,
};

pub fn program<'src, I>() -> impl EepyParser<'src, I, Program>
where
    I: EepyInput<'src>,
{
    statement()
        .or(expr()
            .then_ignore(just(TokenType::Semicolon))
            .map(crate::ast::Statement::Expr)
            .ast())
        .map(Node::Statement)
        .ast()
        .repeated()
        .collect()
        .map(Program)
}
