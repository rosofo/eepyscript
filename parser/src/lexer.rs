use logos::Logos;
use variantly::Variantly;

#[derive(Debug, Logos, Variantly, PartialEq, Clone)]
#[logos(skip r"[ \t\r\n\f]+")]
pub enum TokenType {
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
    Identifier,
    #[token(".")]
    Dot,
    #[token("{")]
    RightBrace,
    #[token("}")]
    LeftBrace,
    #[token(":")]
    Colon,
    #[token("...")]
    Ellipsis,
    #[regex("[0-9_]+")]
    LiteralInteger,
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
