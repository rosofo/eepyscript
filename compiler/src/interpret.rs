use parser::ast::{Expr, Func, Program, Statement};

use crate::scope::Scope;

pub fn evaluate(scope: &Scope, expr: Expr) -> i32 {
    match expr {
        Expr::I32(int) => int,
        Expr::Add(l, r) => evaluate(scope, *l) + evaluate(scope, *r),
        Expr::Sub(l, r) => evaluate(scope, *l) - evaluate(scope, *r),
        Expr::Mul(l, r) => evaluate(scope, *l) * evaluate(scope, *r),
        Expr::Div(l, r) => evaluate(scope, *l) / evaluate(scope, *r),
        Expr::Call(name, args) => {
            let Expr::Ident(name) = name else {
                panic!();
            };
            let Expr::Func(Func(params, body)) = scope.get(name).unwrap() else {
                panic!();
            };
            let scope =
                scope.wrap(Scope::new().with_assignments(params.into_iter().zip(args.into_iter())));
            interpret(&scope, body.statements).unwrap()
        }

        _ => todo!(),
    }
}

pub fn interpret(scope: &Scope, statements: impl IntoIterator<Item = Statement>) -> Option<Expr> {}

#[cfg(test)]
mod tests {
    use parser::{ast::Node, parse};

    use crate::interpret::evaluate;

    #[test]
    fn test_expr() {
        let (output, _) = parse("testing.zzz".to_string(), "1 + 2 + 3 + 4;");
        let result = evaluate(match output.unwrap().0[0].clone() {
            Node::Expr(expr) => expr,
            _ => unreachable!(),
        });
        dbg!(result);
    }
}
