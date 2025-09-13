use std::ops::Range;

use ariadne::{Color, Label, Report, ReportKind};
use chumsky::{Parser, error::Rich, extra, input::ValueInput, span::SimpleSpan};

use crate::lexer::TokenType;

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

pub fn parse_with<'src, T, I: EepyInput<'src>>(
    name: String,
    parser: impl EepyParser<'src, I, T>,
    stream: I,
) -> (Option<T>, Vec<Report<'src, (String, Range<usize>)>>) {
    let (output, errs) = parser.parse(stream).into_output_errors();
    dbg!(&errs);

    let reports = errs.into_iter().map(|e| {
        Report::build(
            ReportKind::Error,
            (name.clone(), e.span().start..e.span().end),
        )
        .with_message(e.clone())
        .with_label(
            Label::new((name.clone(), e.span().into_range()))
                .with_message(e.reason())
                .with_color(Color::Red),
        )
        .with_labels(e.contexts().map(|(pat, span)| {
            Label::new((name.clone(), span.into_range()))
                .with_message(format!("while parsing {}", pat))
        }))
        .finish()
    });

    (output, reports.collect())
}
