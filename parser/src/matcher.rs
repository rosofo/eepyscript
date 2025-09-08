use logos::{Lexer, Span};

use crate::lexer::TokenType;

#[derive(Debug, Clone)]
pub struct Match<T> {
    pub output: T,
    pub span: Span,
    pub scope: Option<Span>,
}

pub type MatcherReturn<T> = Option<Match<T>>;

pub trait Matcher {
    type Output;
    fn try_consume(self, draft_lexer: &mut Lexer<TokenType>) -> MatcherReturn<Self::Output>;
}

impl<T, F: FnMut(&mut Lexer<TokenType>) -> MatcherReturn<T>> Matcher for F {
    type Output = T;
    fn try_consume(mut self, draft_lexer: &mut Lexer<TokenType>) -> MatcherReturn<Self::Output> {
        self(draft_lexer)
    }
}

pub fn int(draft_lexer: &mut Lexer<TokenType>) -> MatcherReturn<TokenType> {
    let token = draft_lexer.next()?.ok()?;
    if let TokenType::LiteralInteger = token {
        Some(Match {
            output: token,
            span: draft_lexer.span(),
            scope: None,
        })
    } else {
        None
    }
}

pub fn just(single: TokenType) -> impl Matcher {
    move |draft_lexer: &mut Lexer<TokenType>| {
        let token = draft_lexer.next()?.ok()?;
        if single == token {
            Some(Match {
                output: token,
                span: draft_lexer.span(),
                scope: None,
            })
        } else {
            None
        }
    }
}

pub fn pair(open: TokenType, close: TokenType) -> impl Matcher {
    |draft_lexer: &mut Lexer<TokenType>| -> MatcherReturn<()> {
        let token = draft_lexer.next()?.ok()?;
        if token == open {}
    }
}
