use itertools::*;
use std::collections::HashMap;

use parser::ast::{self, Assignment, Body, Expr, Node, Program, Statement};
use petgraph::graph::NodeIndex;
use tracing::{info, instrument};

use crate::{
    builtins::{BUILTINS, builtin},
    memory::{Func, Stack, Value},
};

#[derive(Debug)]
pub struct Interpreter {
    stack: Stack,
}
impl Default for Interpreter {
    fn default() -> Self {
        let mut stack = Stack::default();
        stack.push_frame();

        Self { stack }
    }
}

impl Interpreter {
    #[instrument(skip_all)]
    pub fn interpret(&mut self, program: &Program) -> i32 {
        for node in program.0.iter() {
            match node {
                &Node::Statement(ref stmt) => {
                    self.run_statement(stmt);
                }
            }
        }

        0
    }
    #[instrument(skip_all)]
    fn run_statement(&mut self, stmt: &Statement) -> Option<Value> {
        info!(?stmt, "running statement");
        match stmt {
            parser::ast::Statement::Assignment(assignment) => self.assign(assignment),
            parser::ast::Statement::Return(ret_expr) => {
                let val = self.eval_expr(ret_expr);
                self.stack.pop_frame();
                return val;
            }
            parser::ast::Statement::Expr(expr) => {
                self.eval_expr(expr);
            }
        }
        None
    }
    #[instrument(skip_all)]
    fn assign(&mut self, assignment: &Assignment) {
        let Assignment { name, expr } = assignment;
        let val = self.eval_expr(expr).expect("no value");
        self.stack.push_val(name.clone(), val);
    }
    #[instrument(skip_all)]
    fn eval_expr(&mut self, expr: &Expr) -> Option<Value> {
        match expr {
            &Expr::I32(int) => Some(Value::I32(int)),
            &Expr::Ident(ref name) => {
                let val = self.resolve_var(name);
                Some(val.clone())
            }
            &Expr::Call(ref name, ref args) => {
                if let Expr::Ident(name) = &**name
                    && BUILTINS.contains(name.as_str())
                {
                    builtin(
                        name,
                        &args
                            .iter()
                            .map(|arg| self.eval_expr(arg))
                            .flatten()
                            .collect::<Vec<_>>(),
                    )
                } else {
                    let Some(Value::Func(ref func)) = self.eval_expr(&*name) else {
                        panic!()
                    };
                    Some(self.call(func, args))
                }
            }
            &Expr::Func(ast::Func(ref params, ref body)) => {
                let value = Value::Func(Func {
                    params: params.iter().map(|par| par.name.clone()).collect(),
                    body: body.clone(),
                });
                Some(value)
            }
            &Expr::Add(ref a, ref b) => Some(Value::I32(
                self.eval_expr(a)?.i32().unwrap() + self.eval_expr(b)?.i32().unwrap(),
            )),
            &Expr::Sub(ref a, ref b) => Some(Value::I32(
                self.eval_expr(a)?.i32().unwrap() - self.eval_expr(b)?.i32().unwrap(),
            )),
            &Expr::Mul(ref a, ref b) => Some(Value::I32(
                self.eval_expr(a)?.i32().unwrap() * self.eval_expr(b)?.i32().unwrap(),
            )),
            &Expr::Div(ref a, ref b) => Some(Value::I32(
                self.eval_expr(a)?.i32().unwrap() / self.eval_expr(b)?.i32().unwrap(),
            )),
        }
    }

    #[instrument(skip_all)]
    fn bind_func<'a, 'b>(&'a mut self, func: &'b Func, args: &'b [Expr]) -> &'b Body {
        self.stack.push_frame();
        for (param, arg) in func.params.iter().zip(args.iter()) {
            self.assign(&Assignment {
                name: param.clone(),
                expr: arg.clone(),
            })
        }
        info!(?args, "Bound function call");
        &func.body
    }
    #[instrument(skip_all)]
    fn call(&mut self, func: &Func, args: &[Expr]) -> Value {
        let bound_block = self.bind_func(func, args);
        for stmt in bound_block.statements.iter() {
            if let Some(value) = self.run_statement(stmt) {
                return value;
            }
        }
        panic!();
    }

    #[instrument(skip_all)]
    fn resolve_var(&self, name: &str) -> &Value {
        self.stack.resolve(name).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use ariadne::sources;
    use parser::{
        ast::{Node, Program},
        parse,
    };
    use tracing::info;

    use crate::{interpret::Interpreter, memory::Value};

    fn run(src: &str) -> Interpreter {
        let (program, reports) = parse("testing.zzz".to_string(), src);
        if !reports.is_empty() {
            for report in reports {
                report
                    .eprint(sources(vec![("testing.zzz".to_string(), src)]))
                    .unwrap();
            }
            panic!();
        }
        let program = program.unwrap();
        let mut interp = Interpreter::default();
        interp.interpret(&program);
        interp
    }

    #[test_log::test]
    fn test_eval_simple() {
        let program = Program(vec![Node::Statement(parser::ast::Statement::Expr(
            parser::ast::Expr::I32(1),
        ))]);
        Interpreter::default().interpret(&program);
    }

    #[test_log::test]
    fn test_assign_and_eval() {
        let src = "x = 1; x;";
        let interp = run(src);

        assert_eq!(interp.stack[0], ("x".to_string(), Value::I32(1)));
    }
    #[test_log::test]
    fn test_def_func_and_call() {
        let src = "fn f(x, y) {return x + y;} f(1, 2);";
        let interp = run(src);
        dbg!(&interp);
    }
    #[test_log::test]
    fn test_printing() {
        let src = "fn f(x, y) {return x + y;} print(f(1, 2));";
        let interp = run(src);
    }
}
