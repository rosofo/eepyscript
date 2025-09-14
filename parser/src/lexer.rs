use chumsky::input::{Input, Stream};
use derive_more::Display;
use logos::Logos;
use variantly::Variantly;

use crate::grammar::EepyInput;

#[derive(Debug, Logos, Variantly, Display, PartialEq, Clone)]
#[logos(skip r"[ \t\r\n\f]+")]
pub enum TokenType<'a> {
    #[token(",")]
    Comma,
    #[token("@")]
    At,
    #[token("->")]
    RightArrow,
    #[token("(")]
    LeftParens,
    #[token(")")]
    RightParens,
    #[regex("[a-zA-Z][a-zA-Z0-9_]*")]
    Identifier(&'a str),
    #[token(".")]
    Dot,
    #[token("{")]
    LeftBrace,
    #[token("}")]
    RightBrace,
    #[token(":")]
    Colon,
    #[token("...")]
    Ellipsis,
    #[regex("[0-9_]+")]
    LiteralInteger(&'a str),
    #[regex("[0-9_]+\\.[0-9_]+")]
    LiteralDecimal,
    #[regex(r#""([^"\\\x00-\x1F]|\\(["\\bnfrt/]|u[a-fA-F0-9]{4}))*""#)]
    LiteralString,
    #[token("=")]
    Equal,
    #[token(";")]
    Semicolon,
    #[token(">")]
    GreaterThan,
    #[token("<")]
    LessThan,
    #[regex(r"//.*\n")]
    Comment,
    #[token("&&")]
    DoubleAmpersand,
    #[token("||")]
    DoublePipe,
    #[token("!")]
    ExclamationMark,
    #[token["+"]]
    Plus,
    #[token["-"]]
    Minus,
    #[token["*"]]
    Multiply,
    #[token["/"]]
    Divide,

    // Comparotors
    #[token["!="]]
    NotEqualComparison,
    #[token["=="]]
    DoubleEqualComparison,
    #[token[">="]]
    GreaterEqualComparison,
    #[token["<="]]
    LessEqualComparison,

    // Key words
    #[token("while")]
    WhileKeyword,
    #[token("if")]
    IfKeyword,
    #[token("else")]
    ElseKeyword,
    #[token("sleepy")]
    SleepyKeyword,
    #[token("sleep")]
    SleepKeyword,
    #[token("alarm")]
    AlarmKeyword,
    #[token("wake")]
    WakeKeyword,
    #[token("on")]
    OnKeyword,
    #[token("fn")]
    FnKeyword,
    #[token("return")]
    ReturnKeyword,
    #[token("struct")]
    StructKeyword,
    #[token("impl")]
    ImplKeyword,
    #[token("let")]
    LetKeyword,
    #[token("use")]
    UseKeyword,
    #[token("as")]
    AsKeyword,
    #[token("from")]
    FromKeyword,
    #[token("true")]
    TrueKeyword,
    #[token("false")]
    FalseKeyword,
    #[token("in")]
    InKeyword,
    #[token("distinct")]
    DistinctKeyword,
    #[token("type")]
    TypeKeyword,
}

impl<'src> TokenType<'src> {
    pub fn chumsky_stream(src: &'src str) -> impl EepyInput<'src> {
        let token_iter = Self::lexer(src)
            .spanned()
            // Convert logos errors into tokens. We want parsing to be recoverable and not fail at the lexing stage, so
            // we have a dedicated `Token::Error` variant that represents a token error that was previously encountered
            .map(|(tok, span)| match tok {
                // Turn the `Range<usize>` spans logos gives us into chumsky's `SimpleSpan` via `Into`, because it's easier
                // to work with
                Ok(tok) => (tok, span.into()),
                Err(()) => panic!(),
            });

        // Turn the token iterator into a stream that chumsky can use for things like backtracking
        Stream::from_iter(token_iter)
            // Tell chumsky to split the (Token, SimpleSpan) stream into its parts so that it can handle the spans for us
            // This involves giving chumsky an 'end of input' span: we just use a zero-width span at the end of the string
            .map((0..src.len()).into(), |(t, s): (_, _)| (t, s))
    }
}

#[cfg(test)]
mod tests {
    use logos::Logos;

    use crate::lexer::TokenType;

    #[test]
    fn test_example() {
        let example = r#"fn spawn(l: any...) @ p: Vec2 {
    for x in l {
        spawn(x, p)
    }
}

spawn(Foo Bar) @ entity.position;"#;

        let lexer = TokenType::lexer(example);
        for token in lexer {
            assert!(token.is_ok());
        }
    }
}
