use chumsky::{
    IterParser, Parser,
    pratt::{infix, left},
    prelude::{just, recursive},
    select,
};
use parser_macros::parser;

use crate::{
    ast::{Expr, Statement},
    function::fn_expr,
    grammar::{EepyInput, EepyParser},
    lexer::TokenType,
    statement::statement,
};

#[parser]
pub fn int() -> Expr {
    select! {
            TokenType::LiteralInteger(x) => Expr::I32(x.parse().unwrap()),
    }
}
#[parser]
pub fn ident() -> Expr {
    select! {
            TokenType::Identifier(ident) => Expr::Ident(ident.to_string())
    }
}

pub fn call<'src, I: EepyInput<'src>>(
    expr: impl EepyParser<'src, I, Expr>,
) -> impl EepyParser<'src, I, Expr> {
    use TokenType::*;

    let ident = select! {
        Identifier(ident) => ident
    };

    let params = expr
        .separated_by(just(Comma))
        .collect()
        .delimited_by(just(LeftParens), just(RightParens));

    ident
        .then(params)
        .map(|(ident, params)| Expr::Call(Box::new(Expr::Ident(ident.to_string())), params))
}

pub fn expr<'src, I>() -> impl EepyParser<'src, I, Expr>
where
    I: EepyInput<'src>,
{
    use TokenType::*;
    recursive(|expr| {
        int()
            .or(call(expr.clone()))
            .or(ident())
            .or(expr
                .delimited_by(just(LeftParens), just(RightParens))
                .labelled("parenthesised expression"))
            .pratt((
                // prefix(2, just(Minus), |_, x: i64, _| -x),
                infix(left(1), just(Multiply), |x, _, y, _| {
                    Expr::Mul(Box::new(x), Box::new(y))
                }),
                infix(left(1), just(Divide), |x, _, y, _| {
                    Expr::Div(Box::new(x), Box::new(y))
                }),
                infix(left(0), just(Plus), |x, _, y, _| {
                    Expr::Add(Box::new(x), Box::new(y))
                }),
                infix(left(0), just(Minus), |x, _, y, _| {
                    Expr::Sub(Box::new(x), Box::new(y))
                }),
            ))
            .labelled("expression")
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
