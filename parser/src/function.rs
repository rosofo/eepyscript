use crate::ast::AST;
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
            name: name,
            expr: (Expr::Func((Func(params, body), e.span()).into()), e.span()).into(),
        })
        .ast()
        .map(Statement::LetAssignment)
        .ast()
        .labelled("FnDef")
        .as_context()
}

#[parser]
pub fn fn_expr(statement: impl EepyParser<'src, I, AST<Statement>>) -> Expr {
    use TokenType::*;

    just(FnKeyword)
        .ignore_then(params())
        .then(body(statement))
        .map(|(params, body)| Func(params, body))
        .ast()
        .map(Expr::Func)
        .ast()
        .labelled("FnExpr")
        .as_context()
}
