use logos::Logos;

use crate::{grammar::atom, lexer::TokenType, state::ParseState};

pub mod ast;
pub mod grammar;
pub mod lexer;
pub mod matcher;
pub mod state;

pub struct Parser<'a> {
    state: ParseState<'a>,
}

impl<'a> Parser<'a> {
    pub fn new(source: &'a str) -> Self {
        let lexer = TokenType::lexer(source);
        Self {
            state: ParseState::new_with_index(source, lexer),
        }
    }
    pub fn parse(&mut self) {
        let ast = atom(&mut self.state);
        dbg!(ast);
    }
}

#[cfg(test)]
mod tests {
    use crate::Parser;

    #[test]
    fn test_parse() {
        Parser::new("1").parse();
    }
}
