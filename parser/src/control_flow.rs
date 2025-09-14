use crate::{
    ast::{AST, Else, If, While},
    expr::{self, expr},
    function::body,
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
pub fn if_statement(statement: impl EepyParser<'src, I, AST<Statement>>) -> If {
    use TokenType::*;

    let basic = just(IfKeyword)
        .ignore_then(expr().labelled("predicate").as_context())
        .then(body(statement.clone()));

    let first = basic.clone().map(|(expr, body)| If(expr, body, None)).ast();
    let elseif = just(ElseKeyword)
        .ignore_then(basic.clone())
        .map(|(expr, body)| Else::ElseIf(expr, body, None))
        .ast();
    let last = just(ElseKeyword)
        .ignore_then(body(statement))
        .map(|body| Else::Else(body))
        .ast();

    let result = first
        .then(elseif.repeated().collect::<Vec<_>>().or_not())
        .then(last.or_not());
    result.map(|((first, elseifs), last)| transform_if_else(first, elseifs, last))
}

fn transform_if_else(
    mut first: AST<If>,
    elseifs: Option<Vec<AST<Else>>>,
    else_body: Option<AST<Else>>,
) -> AST<If> {
    first.2 = else_body;
    if let Some(elseifs) = elseifs {
        for mut next in elseifs.into_iter().rev() {
            let Else::ElseIf(_, _, rest) = &mut *next else {
                panic!();
            };
            let tail = first.2.take();
            *rest = tail.map(Box::new);
            first.2 = Some(next);
        }
    }
    first
}

#[parser]
pub fn while_loop(statement: impl EepyParser<'src, I, AST<Statement>>) -> While {
    use TokenType::*;

    just(WhileKeyword)
        .ignore_then(expr())
        .then(body(statement))
        .map(|(predicate, body)| While { predicate, body })
        .ast()
}
