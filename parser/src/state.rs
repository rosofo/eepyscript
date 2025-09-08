use logos::{Lexer, Span};

use crate::{
    lexer::TokenType,
    matcher::{Matcher, MatcherReturn},
};

pub struct ParseState<'a> {
    source: &'a str,
    lexer: Lexer<'a, TokenType>,
}

impl<'a> ParseState<'a> {
    pub fn new_with_index(source: &'a str, lexer: Lexer<'a, TokenType>) -> Self {
        Self { source, lexer }
    }

    pub fn slice(&self, span: Span) -> &str {
        &self.source[span]
    }

    pub fn try_consume<T>(&mut self, matcher: impl Matcher<Output = T>) -> MatcherReturn<T> {
        let mut draft = self.lexer.clone();
        let result = matcher.try_consume(&mut draft);
        if result.is_some() {
            self.merge(draft);
        }
        result
    }

    fn merge(&mut self, draft_lexer: Lexer<TokenType>) {
        let span = draft_lexer.span();
        let pos = span.start;
        let diff = pos.saturating_sub(self.lexer.span().start);
        if diff > 0 {
            while self.lexer.span() != span {
                self.lexer.next();
            }
        }
    }
}
