use chumsky::prelude::*;
use parser_macros::parser;

use crate::{
    ast::{Assignment, Expr, Func, Param, Scope, Statement},
    grammar::{EepyInput, EepyParser},
    lexer::TokenType,
};

#[parser]
pub fn params() -> Vec<Param> {
    use TokenType::*;
    select! {Identifier(ident) => ident}
        .separated_by(just(Comma))
        .collect::<Vec<_>>()
        .delimited_by(just(LeftParens), just(RightParens))
        .map(|idents| {
            idents
                .into_iter()
                .map(|ident| Param {
                    name: ident.to_string(),
                })
                .collect()
        })
        .labelled("Params")
}

#[parser]
pub fn body(statement: impl EepyParser<'src, I, Statement>) -> Scope {
    use TokenType::*;

    statement
        .repeated()
        .collect::<Vec<_>>()
        .delimited_by(just(LeftBrace), just(RightBrace))
        .map(|stms| Scope { statements: stms })
        .labelled("Body")
}

pub fn fn_definition<'src, I>(
    statement: impl EepyParser<'src, I, Statement>,
) -> impl EepyParser<'src, I, Statement>
where
    I: EepyInput<'src>,
{
    use TokenType::*;
    let ident = just(FnKeyword).ignore_then(select! {Identifier(ident) => ident});
    ident
        .then(params())
        .then(body(statement))
        .map(|((name, params), body)| {
            Statement::Assignment(Assignment {
                name: name.to_string(),
                expr: Expr::Func(Func(params, body)),
            })
        })
        .labelled("FnDef")
}

#[parser]
pub fn fn_expr(statement: impl EepyParser<'src, I, Statement>) -> Expr {
    use TokenType::*;

    just(FnKeyword)
        .ignore_then(params())
        .then(body(statement))
        .map(|(params, body)| Expr::Func(Func(params, body)))
        .labelled("FnExpr")
}
