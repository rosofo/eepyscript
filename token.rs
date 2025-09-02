use logos::{Lexer, Logos, Source};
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
    #[regex("0b[01_]+")]
    LiteralBase2,
    #[regex("[0-9_]+")]
    LiteralBase10Integer,
    #[regex("[0-9_]+\\.[0-9_]+")]
    LiteralBase10Decimal,
    #[regex("0x[a-fA-F_]+")]
    LiteralBase16,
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
    #[token("[")]
    RightSquareBracket,
    #[token("]")]
    LeftSquareBracket,
    #[token("__!")]
    Intrinsic,
    #[token("&")]
    Ampersand,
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
    EqualEqualComparison,
    #[token[">="]]
    GreaterThanEqualComparison,
    #[token["<="]]
    LessThanEqualComparison,

    // Key words
    #[token("fn")]
    FnKeyWord,
    #[token("return")]
    ReturnKeyWord,
    #[token("struct")]
    StructKeyWord,
    #[token("trait")]
    TraitKeyWord,
    #[token("impls")]
    ImplsKeyWord,
    #[token("let")]
    LetKeyWord,
    #[token("const")]
    ConstKeyWord,
    #[token("import")]
    ImportKeyWord,
    #[token("as")]
    AsKeyWord,
    #[token("from")]
    FromKeyWord,
    #[token("private")]
    PrivateKeyWord,
    #[token("true")]
    TrueKeyWord,
    #[token("false")]
    FalseKeyWord,
}

// fn get_sign<'src>(str: &'src str) -> (Option<NumberSign>, &'src str) {
//     let sign = str.chars().nth(0).unwrap();
//     let sign = match sign {
//         '+' => Some(NumberSign::Plus),
//         '-' => Some(NumberSign::Minus),
//         _ => None,
//     };

//     if sign.is_some() {
//         return (sign, str.slice(1..str.len()).unwrap());
//     }
//     return (sign, str);
// }
// fn parse_integer<'src>(l: &mut Lexer<'src, TokenType<'src>>) -> Option<Integer<'src>> {
//     let s = l.slice();
//     let (sign, rest) = get_sign(s);
//     return Some(Integer {
//         sign,
//         integral_digits: rest,
//     });
// }

// fn parse_decimal<'src>(l: &mut Lexer<'src, TokenType<'src>>) -> Option<Decimal<'src>> {
//     let s = l.slice();
//     let (sign, rest) = get_sign(s);
//     let (integral, fractional) = rest.split_once('.').unwrap();
//     return Some(Decimal {
//         sign,
//         integral_digits: integral,
//         fractional_digits: fractional,
//     });
// }
// pub struct Token {
//     pub token_type: TokenType,
// }
