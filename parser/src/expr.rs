use chumsky::{
    IterParser, Parser,
    input::MapExtra,
    pratt::{infix, left},
    prelude::{choice, just, recursive},
    select,
};
use parser_macros::parser;

use crate::{
    ast::{AST, BinaryOp, Expr, Op},
    grammar::{EepyExtra, EepyInput, EepyParser},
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
    .map(Box::new);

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
                infix(left(3), just(NotEqualComparison).to(Op::Ne).ast(), infix_op),
                infix(
                    left(3),
                    just(DoubleEqualComparison).to(Op::Eq).ast(),
                    infix_op,
                ),
                infix(left(3), just(GreaterThan).to(Op::Gt).ast(), infix_op),
                infix(
                    left(3),
                    just(GreaterEqualComparison).to(Op::Ge).ast(),
                    infix_op,
                ),
                infix(left(3), just(LessThan).to(Op::Lt).ast(), infix_op),
                infix(
                    left(3),
                    just(LessEqualComparison).to(Op::Le).ast(),
                    infix_op,
                ),
                infix(left(2), just(Multiply).to(Op::Mul).ast(), infix_op),
                infix(left(2), just(Divide).to(Op::Div).ast(), infix_op),
                infix(left(1), just(Plus).to(Op::Add).ast(), infix_op),
                infix(left(1), just(Minus).to(Op::Sub).ast(), infix_op),
            ))
            .labelled("expression")
            .as_context()
    })
}

fn infix_op<'src, I: EepyInput<'src>>(
    lhs: AST<Expr>,
    op: AST<Op>,
    rhs: AST<Expr>,
    extra: &mut MapExtra<'src, '_, I, EepyExtra<'src>>,
) -> AST<Expr> {
    let span = extra.span();

    (
        Expr::BinaryOp(
            (
                BinaryOp {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            )
                .into(),
        ),
        span,
    )
        .into()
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
