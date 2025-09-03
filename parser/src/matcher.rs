use logos::{Lexer, Span};

use crate::lexer::TokenType;

type MatcherReturn = Option<Vec<(TokenType, Span)>>;

pub trait Matcher {
    fn try_consume(self, draft_lexer: &mut Lexer<TokenType>) -> MatcherReturn;
}

impl<F: FnMut(&mut Lexer<TokenType>) -> MatcherReturn> Matcher for F {
    fn try_consume(mut self, draft_lexer: &mut Lexer<TokenType>) -> MatcherReturn {
        self(draft_lexer)
    }
}

pub fn int(draft_lexer: &mut Lexer<TokenType>) -> MatcherReturn {
    let token = draft_lexer.next()?.ok()?;
    if let TokenType::LiteralInteger = token {
        Some(vec![(token, draft_lexer.span())])
    } else {
        None
    }
}

pub fn just(single: TokenType) -> impl Matcher {
    move |draft_lexer: &mut Lexer<TokenType>| {
        let token = draft_lexer.next()?.ok()?;
        if single == token {
            Some(vec![(token, draft_lexer.span())])
        } else {
            None
        }
    }
}
