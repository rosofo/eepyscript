use logos::Logos;

use crate::{
    cursor::{Cursor, SliceCursor},
    lexer::TokenType,
};

pub mod ast;
pub mod maths;

pub fn parse(source: &str) {
    let tokens = TokenType::lexer(source).spanned().collect::<Vec<_>>();
    let mut cursor = SliceCursor::new(&tokens).unwrap();
    cursor.next().unwrap();
}
