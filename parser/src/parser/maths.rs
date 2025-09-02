use logos::Lexer;
use std::{cell::LazyCell, collections::HashMap, sync::LazyLock};
use thiserror::Error;

use crate::{
    cursor::{Cursor, CursorError, SliceCursor},
    lexer::TokenType,
    parser::ast::ParseTree,
};

#[derive(Debug, Error)]
pub enum MathsParseError {
    #[error("Failed while lexing")]
    LexError(#[from] CursorError),
}

type Result<T> = std::result::Result<T, MathsParseError>;

#[derive(Debug, PartialEq, PartialOrd, strum::EnumDiscriminants)]
pub enum MathNode {
    I32(i32),
    F32(f32),
    Plus,
    Minus,
    Mul,
    Div,
}

impl MathNode {
    const TOKENS: &[TokenType] = &[
        TokenType::LiteralDecimal,
        TokenType::LiteralInteger,
        TokenType::Plus,
        TokenType::Minus,
        TokenType::Multiply,
        TokenType::Divide,
    ];
}

pub fn parse_math_expr(cursor: &mut SliceCursor<TokenType>) -> Result<ParseTree<MathNode>> {
    let mut tree = ParseTree::<MathNode>::new();
    while MathNode::TOKENS.contains(cursor.peek_next()?) {
        match *cursor.next()? {
            TokenType::

        }
    }
    todo!()
}
