use chumsky::{container::Seq, prelude::*};
use parser_macros::parser;

use crate::{
    ast::{Param, Scope, Statement},
    expr::expr,
    grammar::{EepyInput, EepyParser},
    lexer::TokenType,
};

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
        .map(|((name, params), body)| Statement::FnDef {
            name: name.to_string(),
            params,
            body,
        })
        .labelled("FnDef")
}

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

#[parser]
pub fn statement() -> Statement {
    use TokenType::*;
    recursive(|rec| choice((fn_definition(rec.clone()), ret()))).labelled("Statement")
}

#[parser]
pub fn ret() -> Statement {
    use TokenType::*;

    just(ReturnKeyword)
        .ignore_then(expr())
        .then_ignore(just(Semicolon))
        .map(|ret| Statement::Return(ret))
        .labelled("return statement")
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, fs::File};

    use ariadne::{Cache, FileCache, FnCache, Source, sources};

    use crate::{grammar::parse_with, lexer::TokenType, statement::statement};

    #[test]
    fn test_parsing_statements() {
        let src = "fn foo(x, y) {
            fn bar(a) {}
        }";
        let stream = TokenType::chumsky_stream(src);
        let (parsed, reports) = parse_with("testing.zzz".to_string(), statement(), stream);
        if reports.is_empty() {
            dbg!(parsed.unwrap());
        } else {
            for report in reports {
                report
                    .eprint(sources(vec![("testing.zzz".to_string(), src)]))
                    .unwrap();
            }
        }
    }
    #[test]
    fn test_parsing_return() {
        let src = "fn foo(x, y) {
            return 1 + 3;
        }";
        let stream = TokenType::chumsky_stream(src);
        let (parsed, reports) = parse_with("testing.zzz".to_string(), statement(), stream);
        if reports.is_empty() {
            dbg!(parsed.unwrap());
        } else {
            for report in reports {
                report
                    .eprint(sources(vec![("testing.zzz".to_string(), src)]))
                    .unwrap();
            }
        }
    }
}
