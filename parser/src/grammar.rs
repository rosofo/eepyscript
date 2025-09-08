use ariadne::{Color, Label, Report, ReportKind, Source};
use chumsky::{
    Parser,
    error::{Error, Rich},
    extra,
    input::{IterInput, ValueInput},
    pratt::{self, infix, left, prefix},
    prelude::{choice, just, nested_delimiters, one_of, recursive, via_parser},
    recursive, select,
    span::SimpleSpan,
};

use crate::{ast::AST, lexer::TokenType};

pub trait EepyInput<'src>: ValueInput<'src, Token = TokenType<'src>, Span = SimpleSpan> {}
impl<'src, T> EepyInput<'src> for T where
    T: ValueInput<'src, Token = TokenType<'src>, Span = SimpleSpan>
{
}

pub type EepyExtra<'src> = extra::Err<Rich<'src, TokenType<'src>>>;

pub trait EepyParser<'src, I, T>: Parser<'src, I, T, EepyExtra<'src>> + Clone
where
    I: ValueInput<'src, Token = TokenType<'src>, Span = SimpleSpan>,
{
}
impl<'src, I, T, U> EepyParser<'src, I, T> for U
where
    U: Parser<'src, I, T, EepyExtra<'src>> + Clone,
    I: EepyInput<'src>,
{
}

pub fn int<'src, I>() -> impl EepyParser<'src, I, AST>
where
    I: EepyInput<'src>,
{
    select! {
            TokenType::LiteralInteger(x) => AST::I32(x.parse().unwrap()),
    }
}

pub fn expr<'src, I>() -> impl EepyParser<'src, I, AST>
where
    I: EepyInput<'src>,
{
    use TokenType::*;
    recursive(|expr| {
        int()
            .or(expr.delimited_by(just(LeftParens), just(RightParens)))
            .pratt((
                // prefix(2, just(Minus), |_, x: i64, _| -x),
                infix(left(1), just(Multiply), |x, _, y, _| {
                    AST::Mul(Box::new(x), Box::new(y))
                }),
                infix(left(1), just(Divide), |x, _, y, _| {
                    AST::Div(Box::new(x), Box::new(y))
                }),
                infix(left(0), just(Plus), |x, _, y, _| {
                    AST::Add(Box::new(x), Box::new(y))
                }),
                infix(left(0), just(Minus), |x, _, y, _| {
                    AST::Sub(Box::new(x), Box::new(y))
                }),
            ))
    })
}

pub fn parse_with<'src, I: EepyInput<'src>>(
    parser: impl EepyParser<'src, I, AST>,
    stream: I,
) -> (Option<AST>, Vec<Report<'src>>) {
    let (output, errs) = parser.parse(stream).into_output_errors();
    let reports = errs.into_iter().map(|e| {
        Report::build(ReportKind::Error, e.span().start..e.span().end)
            .with_message(e.clone())
            .with_label(
                Label::new(e.span().into_range())
                    .with_message(e.reason())
                    .with_color(Color::Red),
            )
            .finish()
    });

    (output, reports.collect())
}

#[cfg(test)]
mod tests {
    use ariadne::Source;
    use chumsky::Parser;

    use crate::{
        grammar::{expr, int, parse_with},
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
        let src = "31 + 3 - 1 * 3 + 2";
        let stream = TokenType::chumsky_stream(src);
        let (output, reports) = parse_with(expr(), stream);
        for report in reports {
            report.eprint(Source::from(src)).unwrap();
        }
        dbg!(output.unwrap());
    }
}
