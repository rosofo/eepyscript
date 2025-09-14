use crate::{
    ast::{AST, Dependency, SleepyFunc, Wakeup},
    expr::expr,
};
use chumsky::prelude::*;
use parser_macros::parser;

use crate::{
    ast::{Assignment, Body, Expr, Func, Param, Statement},
    grammar::{EepyInput, EepyParser},
    lexer::TokenType,
    util::AstParserExt,
};

#[parser]
pub fn params() -> Vec<Param> {
    use TokenType::*;
    select! {Identifier(ident) => ident.to_string()}
        .ast()
        .separated_by(just(Comma))
        .collect::<Vec<_>>()
        .delimited_by(just(LeftParens), just(RightParens))
        .map(|idents| {
            idents
                .into_iter()
                .map(|ident| Param { name: ident })
                .collect::<Vec<_>>()
        })
        .ast()
        .labelled("Params")
        .as_context()
}

#[parser]
pub fn body(statement: impl EepyParser<'src, I, AST<Statement>>) -> Body {
    use TokenType::*;

    statement
        .repeated()
        .collect::<Vec<_>>()
        .delimited_by(just(LeftBrace), just(RightBrace))
        .map(|stms| Body { statements: stms })
        .ast()
        .labelled("Body")
        .as_context()
}

#[parser]
pub fn fn_definition(statement: impl EepyParser<'src, I, AST<Statement>>) -> Statement {
    use TokenType::*;
    let ident = just(FnKeyword)
        .ignore_then(select! {Identifier(ident) => ident.to_string()})
        .ast();
    ident
        .then(params())
        .then(body(statement))
        .map_with(|((name, params), body), e| Assignment {
            name,
            expr: (
                Expr::Func((Func { body, params }, e.span()).into()),
                e.span(),
            )
                .into(),
        })
        .ast()
        .map(Statement::LetAssignment)
        .ast()
        .labelled("FnDef")
        .as_context()
}
#[parser]
pub fn sleepy_fn_definition(statement: impl EepyParser<'src, I, AST<Statement>>) -> Statement {
    use TokenType::*;
    let ident = just(SleepyKeyword)
        .ignore_then(just(FnKeyword))
        .ignore_then(select! {Identifier(ident) => ident.to_string()})
        .ast();
    ident
        .then(params())
        .then(dependencies())
        .then(body(statement))
        .map_with(|(((name, params), dependencies), body), e| Assignment {
            name,
            expr: (
                Expr::SleepyFunc(
                    (
                        SleepyFunc {
                            body,
                            params,
                            dependencies,
                        },
                        e.span(),
                    )
                        .into(),
                ),
                e.span(),
            )
                .into(),
        })
        .ast()
        .map(Statement::LetAssignment)
        .ast()
        .labelled("SleepyFnDef")
        .as_context()
}

#[parser]
pub fn sleepy_fn_expr(statement: impl EepyParser<'src, I, AST<Statement>>) -> Expr {
    use TokenType::*;

    let kws = just(SleepyKeyword).ignore_then(just(FnKeyword));
    kws.ignore_then(params())
        .then(dependencies())
        .then(body(statement))
        .map(|((params, dependencies), body)| SleepyFunc {
            body,
            dependencies,
            params,
        })
        .ast()
        .map(Expr::SleepyFunc)
        .ast()
}

#[parser]
pub fn dependencies() -> Vec<AST<Dependency>> {
    use TokenType::*;
    let kws = just(WakeKeyword).ignore_then(just(OnKeyword));
    let deps = wakeup()
        .map(Dependency::Wakeup)
        .ast()
        .separated_by(just(Comma))
        .collect::<Vec<_>>()
        .ast();
    kws.ignore_then(deps)
}

#[parser]
pub fn wakeup() -> Wakeup {
    expr().map(|expr| Wakeup { alarm: expr }).ast()
}

#[parser]
pub fn fn_expr(statement: impl EepyParser<'src, I, AST<Statement>>) -> Expr {
    use TokenType::*;

    just(FnKeyword)
        .ignore_then(params())
        .then(body(statement))
        .map(|(params, body)| Func { params, body })
        .ast()
        .map(Expr::Func)
        .ast()
        .labelled("FnExpr")
        .as_context()
}
