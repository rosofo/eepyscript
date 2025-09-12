use crate::{builtins::BuiltinError, prelude::*};

use parser::ast::{self, AST, Assignment, Body, Expr, Node, Program, Statement};
use thiserror::Error;
use tracing::{info, instrument};

use crate::{
    builtins::{BUILTINS, builtin},
    memory::{Func, Stack, Value},
};

#[derive(Error, Debug)]
pub enum InterpreterError {
    #[error(
        "Builtin function '{name}' was used where a value is expected, but no value was returned."
    )]
    BuiltinNoReturn { name: String },
    #[error("Function didn't return a value where one was expected")]
    NoReturn,
    #[error("Unable to resolve variable '{name}'")]
    UnresolvedVar { name: String },
    #[error("Type Error:")]
    TypeError(
        #[source]
        #[from]
        TypeError,
    ),
    #[error("Builtin Error:")]
    BuiltinError(
        #[source]
        #[from]
        BuiltinError,
    ),
    #[error(
        "Function received wrong amount of arguments. Expected: {expected}, Received: {received}"
    )]
    WrongArgCount { expected: usize, received: usize },
}

#[derive(Error, Debug)]
pub enum TypeError {
    #[error("Value does not support calling as a function")]
    CalledNonFunc,
}

pub type Result<T> = std::result::Result<T, InterpreterError>;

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
    pub fn interpret(&mut self, program: &Program) -> Result<()> {
        for node in program.0.iter() {
            match &**node {
                Node::Statement(stmt) => {
                    self.run_statement(stmt)?;
                }
            }
        }
        Ok(())
    }
    #[instrument(skip_all)]
    fn run_statement(&mut self, stmt: &Statement) -> Result<Option<Value>> {
        info!(?stmt, "running statement");
        match stmt {
            parser::ast::Statement::Assignment(assignment) => {
                self.assign(assignment)?;
                Ok(None)
            }
            parser::ast::Statement::Return(ret_expr) => {
                let val = self.eval_expr(ret_expr)?;
                self.stack.pop_frame();
                return Ok(Some(val));
            }
            parser::ast::Statement::Expr(expr) => match self.eval_expr(expr).map(|v| Some(v)) {
                Err(InterpreterError::BuiltinNoReturn { name: _ })
                | Err(InterpreterError::NoReturn) => Ok(None),
                result => result,
            },
        }
    }
    #[instrument(skip_all)]
    fn assign(&mut self, assignment: &Assignment) -> Result<()> {
        let Assignment { name, expr } = assignment;
        let val = self.eval_expr(expr)?;
        self.stack.push_val(name.clone(), val);
        Ok(())
    }
    #[instrument(skip_all)]
    fn eval_expr(&mut self, expr: &AST<Expr>) -> Result<Value> {
        match expr {
            &Expr::I32(int) => Ok(Value::I32(int)),
            Expr::Ident(name) => {
                let val = self.resolve_var(name)?;
                Ok(val.clone())
            }
            Expr::Call(name, args) => {
                if let Expr::Ident(name) = &**name
                    && BUILTINS.contains(name.as_str())
                {
                    builtin(
                        name,
                        &args
                            .iter()
                            .map(|arg| self.eval_expr(arg))
                            .process_results(|iter| iter.collect_vec())?,
                    )?
                    .ok_or(InterpreterError::BuiltinNoReturn {
                        name: name.to_string(),
                    })
                } else {
                    let func = self.eval_expr(name)?;
                    let Value::Func(ref func) = func else {
                        return Err(InterpreterError::TypeError(TypeError::CalledNonFunc));
                    };
                    self.call(func, args)
                }
            }
            &Expr::Func(ast::Func(ref params, ref body)) => {
                let value = Value::Func(Func {
                    params: params.iter().map(|par| par.name.clone()).collect(),
                    body: body.clone(),
                });
                Ok(value)
            }
            Expr::Add(a, b) => Ok(Value::I32(
                self.eval_expr(a)?.i32().unwrap() + self.eval_expr(b)?.i32().unwrap(),
            )),
            Expr::Sub(a, b) => Ok(Value::I32(
                self.eval_expr(a)?.i32().unwrap() - self.eval_expr(b)?.i32().unwrap(),
            )),
            Expr::Mul(a, b) => Ok(Value::I32(
                self.eval_expr(a)?.i32().unwrap() * self.eval_expr(b)?.i32().unwrap(),
            )),
            Expr::Div(a, b) => Ok(Value::I32(
                self.eval_expr(a)?.i32().unwrap() / self.eval_expr(b)?.i32().unwrap(),
            )),
        }
    }

    #[instrument(skip_all)]
    fn bind_func<'a, 'b>(&'a mut self, func: &'b Func, args: &'b [Expr]) -> Result<&'b Body> {
        if args.len() != func.params.len() {
            return Err(InterpreterError::WrongArgCount {
                expected: func.params.len(),
                received: args.len(),
            });
        }
        self.stack.push_frame();
        for (param, arg) in func.params.iter().zip(args.iter()) {
            self.assign(&Assignment {
                name: param.clone(),
                expr: arg.clone(),
            })?;
        }
        info!(?args, "Bound function call");
        Ok(&func.body)
    }
    #[instrument(skip_all)]
    fn call(&mut self, func: &Func, args: &[Expr]) -> Result<Value> {
        let bound_block = self.bind_func(func, args)?;
        for stmt in bound_block.statements.iter() {
            if let Some(value) = self.run_statement(stmt)? {
                return Ok(value);
            }
        }
        Err(InterpreterError::NoReturn)
    }

    #[instrument(skip_all)]
    fn resolve_var(&self, name: &str) -> Result<&Value> {
        self.stack
            .resolve(name)
            .ok_or_else(|| InterpreterError::UnresolvedVar {
                name: name.to_string(),
            })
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
