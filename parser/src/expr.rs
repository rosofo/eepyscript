use chumsky::{
    IterParser, Parser,
    pratt::{infix, left},
    prelude::{choice, just, recursive},
    select,
};
use parser_macros::parser;

use crate::{
    ast::{AST, Expr},
    grammar::{EepyInput, EepyParser},
    lexer::TokenType,
    util::{AstParserExt, wrap},
};

#[parser]
pub fn int() -> Expr {
    wrap(select! {
            TokenType::LiteralInteger(x) => Expr::I32(x.parse().unwrap()),
    })
}
#[parser]
pub fn ident() -> Expr {
    wrap(select! {
            TokenType::Identifier(ident) => Expr::Ident(ident.to_string())
    })
}

#[parser]
pub fn boolean() -> Expr {
    use TokenType::*;
    choice((just(TrueKeyword).to(true), just(FalseKeyword).to(false)))
        .map(Expr::Bool)
        .ast()
}

#[parser]
pub fn call(expr: impl EepyParser<'src, I, AST<Expr>>) -> Expr {
    use TokenType::*;

    let ident = select! {
        Identifier(ident) => ident
    }
    .map(|ident| Expr::Ident(ident.to_string()))
    .ast()
    .map(|expr| Box::new(expr));

    let params = expr
        .separated_by(just(Comma))
        .collect()
        .delimited_by(just(LeftParens), just(RightParens));

    ident
        .then(params)
        .map(|(ident, params)| Expr::Call(ident, params))
        .ast()
}

#[parser]
pub fn expr() -> Expr {
    use TokenType::*;
    recursive(|expr| {
        int()
            .or(call(expr.clone()))
            .or(ident())
            .or(boolean())
            .or(expr
                .delimited_by(just(LeftParens), just(RightParens))
                .labelled("parenthesised expression")
                .as_context())
            .pratt((
                // prefix(3, just(Minus), |_, x, _| -x),
                infix(left(3), just(NotEqualComparison), |x, _, y, e| {
                    (Expr::Ne(Box::new(x), Box::new(y)), e.span()).into()
                }),
                infix(left(3), just(LessThan), |x, _, y, e| {
                    (Expr::Lt(Box::new(x), Box::new(y)), e.span()).into()
                }),
                infix(left(3), just(LessEqualComparison), |x, _, y, e| {
                    (Expr::Le(Box::new(x), Box::new(y)), e.span()).into()
                }),
                infix(left(3), just(GreaterThan), |x, _, y, e| {
                    (Expr::Gt(Box::new(x), Box::new(y)), e.span()).into()
                }),
                infix(left(3), just(GreaterEqualComparison), |x, _, y, e| {
                    (Expr::Ge(Box::new(x), Box::new(y)), e.span()).into()
                }),
                infix(left(3), just(DoubleEqualComparison), |x, _, y, e| {
                    (Expr::Eq(Box::new(x), Box::new(y)), e.span()).into()
                }),
                infix(left(2), just(Multiply), |x, _, y, e| {
                    AST::from((Expr::Mul(Box::new(x), Box::new(y)), e.span()))
                }),
                infix(left(2), just(Divide), |x, _, y, e| {
                    (Expr::Div(Box::new(x), Box::new(y)), e.span()).into()
                }),
                infix(left(1), just(Plus), |x, _, y, e| {
                    (Expr::Add(Box::new(x), Box::new(y)), e.span()).into()
                }),
                infix(left(1), just(Minus), |x, _, y, e| {
                    (Expr::Sub(Box::new(x), Box::new(y)), e.span()).into()
                }),
            ))
            .labelled("expression")
            .as_context()
    })
}

#[cfg(test)]
mod tests {
    use ariadne::{Source, sources};
    use chumsky::Parser;

    use crate::{
        expr::{expr, int},
        grammar::parse_with,
        lexer::TokenType,
    };

    #[test]
    fn test_parse_int() {
        let src = "31";
        let stream = TokenType::chumsky_stream(src);
        dbg!(int().parse(stream).unwrap());
    }
    #[test]
    fn test_parse_expr() {
        let src = "x + 3 - 1 * y + f(2, 3 - 1)";
        let stream = TokenType::chumsky_stream(src);
        let (output, reports) = parse_with("testing.zzz".to_string(), expr(), stream);
        for report in reports {
            report
                .eprint(sources(vec![("testing.zzz".to_string(), src)]))
                .unwrap();
        }
        dbg!(output.unwrap());
    }
}
