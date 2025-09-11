use chumsky::prelude::*;
use parser_macros::parser;

use crate::{
    ast::{Assignment, Body, Expr, Param, Statement},
    expr::{expr, ident},
    function::fn_definition,
    grammar::{EepyInput, EepyParser},
    lexer::TokenType,
};

#[parser]
pub fn statement() -> Statement {
    recursive(|rec| {
        choice((
            fn_definition(rec.clone()),
            ret(),
            assignment().map(Statement::Assignment),
        ))
    })
    .labelled("Statement")
}

#[parser]
pub fn assignment() -> Assignment {
    use TokenType::*;

    select! {Identifier(ident) => ident}
        .then_ignore(just(Equal))
        .then(expr())
        .then_ignore(just(Semicolon))
        .map(|(name, expr)| Assignment {
            name: name.to_string(),
            expr,
        })
}

#[parser]
pub fn ret() -> Statement {
    use TokenType::*;

    just(ReturnKeyword)
        .ignore_then(expr())
        .then_ignore(just(Semicolon))
        .map(Statement::Return)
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
