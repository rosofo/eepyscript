use chumsky::prelude::*;
use parser_macros::parser;

use crate::{
    ast::{AST, Assignment, Statement},
    control_flow::{if_statement, while_loop},
    expr::expr,
    function::{fn_definition, sleepy_fn_definition},
    grammar::{EepyInput, EepyParser},
    lexer::TokenType,
    util::AstParserExt,
};

#[parser]
pub fn statement() -> Statement {
    use TokenType::*;
    recursive(|rec| {
        choice((
            fn_definition(rec.clone()),
            sleepy_fn_definition(rec.clone()),
            ret(),
            sleep(),
            alarm(),
            let_assignment().map(Statement::LetAssignment).ast(),
            assignment().map(Statement::Assignment).ast(),
            if_statement(rec.clone()).map(Statement::If).ast(),
            while_loop(rec).map(Statement::While).ast(),
            expr()
                .then_ignore(just(Semicolon))
                .map(Statement::Expr)
                .ast(),
        ))
    })
    .labelled("Statement")
    .as_context()
}

#[parser]
pub fn assignment() -> Assignment {
    use TokenType::*;

    select! {Identifier(ident) => ident.to_string()}
        .ast()
        .then_ignore(just(Equal))
        .then(expr())
        .then_ignore(just(Semicolon))
        .map(|(name, expr)| Assignment { name, expr })
        .ast()
}

#[parser]
pub fn let_assignment() -> Assignment {
    use TokenType::*;

    just(LetKeyword).ignore_then(assignment())
}

#[parser]
pub fn ret() -> Statement {
    use TokenType::*;

    just(ReturnKeyword)
        .ignore_then(expr())
        .then_ignore(just(Semicolon))
        .map(Statement::Return)
        .ast()
        .labelled("return statement")
        .as_context()
}

#[parser]
pub fn sleep() -> Statement {
    use TokenType::*;
    just(SleepKeyword)
        .ignore_then(expr().or_not())
        .then_ignore(just(Semicolon))
        .map(Statement::Sleep)
        .ast()
}
#[parser]
pub fn alarm() -> Statement {
    use TokenType::*;
    just(AlarmKeyword)
        .ignore_then(expr().or_not())
        .then_ignore(just(Semicolon))
        .map(Statement::Sleep)
        .ast()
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
