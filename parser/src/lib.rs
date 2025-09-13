use std::ops::Range;

use ariadne::Report;

use crate::{ast::Program, grammar::parse_with, lexer::TokenType};

pub mod ast;
pub mod control_flow;
pub mod expr;
pub mod function;
pub mod grammar;
pub mod lexer;
pub mod program;
pub mod statement;
pub mod util;

pub fn parse<'src>(
    name: String,
    src: &'src str,
) -> (Option<Program>, Vec<Report<'src, (String, Range<usize>)>>) {
    let stream = TokenType::chumsky_stream(src);
    parse_with(name, program::program(), stream)
}
