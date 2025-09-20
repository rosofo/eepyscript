use std::{
    collections::HashMap,
    ops::{Deref, Range},
};

use crate::{
    builtins::BuiltinError,
    memory::SleepyFunc,
    prelude::*,
    sleepy::{Sleepy, SleepyError},
};

use chumsky::{prelude::todo, span::SimpleSpan};
use parser::ast::{
    self, AST, Assignment, BinaryOp, Body, Expr, If, Node, Op, Program, Statement, While,
};
use thiserror::Error;
use tracing::{info, instrument};
use variantly::Variantly;

use crate::{
    builtins::{BUILTINS, builtin},
    memory::{Func, Stack, Value},
};

#[derive(Error, Debug, Variantly)]
pub enum InterpreterError {
    #[error(
        "Builtin function '{name}' was used where a value is expected, but no value was returned."
    )]
    BuiltinNoReturn { name: String, span: Range<usize> },
    #[error("Function didn't return a value where one was expected")]
    NoReturn { func_def_span: Range<usize> },
    #[error("Unable to resolve variable '{name}'")]
    UnresolvedVar { name: String, span: Range<usize> },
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
    WrongArgCount {
        expected: usize,
        received: usize,
        func_def_span: Range<usize>,
        call_span: Range<usize>,
    },
    #[error("Assignment to undeclared variable")]
    UndeclaredAssignment { span: Range<usize> },
    #[error(transparent)]
    Sleepy(#[from] SleepyError),
}

#[derive(Error, Debug)]
pub enum TypeError {
    #[error("Value does not support calling as a function")]
    CalledNonFunc { span: Range<usize> },
    #[error("Expected boolean predicate")]
    NonBoolPredicate { span: Range<usize> },
    #[error("Operator doesn't support this type")]
    Operator {
        span: Range<usize>,
        val_span: Range<usize>,
    },
}

pub type Result<T> = std::result::Result<T, InterpreterError>;

#[derive(Debug)]
pub struct Interpreter {
    pub stack: Stack,
    pub tasks: Vec<Sleepy>,
}
impl Default for Interpreter {
    fn default() -> Self {
        let mut stack = Stack::default();
        stack.push_frame();

        Self {
            stack,
            tasks: Vec::new(),
        }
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
    fn step_tasks(&mut self) -> Result<()> {
        let mut tasks = vec![];
        std::mem::swap(&mut tasks, &mut self.tasks);

        for task in tasks.iter_mut() {
            task.wake(self)?;
        }
        std::mem::swap(&mut tasks, &mut self.tasks);
        Ok(())
    }
    #[instrument(skip_all)]
    pub fn run_statement(&mut self, stmt: &Statement) -> Result<Option<Value>> {
        self.step_tasks()?;
        info!(?stmt, "running statement");
        match stmt {
            parser::ast::Statement::Assignment(assignment) => {
                self.assign(assignment)?;
                Ok(None)
            }
            parser::ast::Statement::LetAssignment(assignment) => {
                self.declare(assignment)?;
                Ok(None)
            }
            parser::ast::Statement::Return(ret_expr) => {
                let val = self.eval_expr(ret_expr)?;
                Ok(Some(val))
            }
            parser::ast::Statement::While(while_loop) => self.while_loop(while_loop),
            parser::ast::Statement::Expr(expr) => match self.eval_expr(expr).map(Some) {
                Err(InterpreterError::BuiltinNoReturn { .. })
                | Err(InterpreterError::NoReturn { .. }) => Ok(None),
                result => result,
            },
            parser::ast::Statement::If(if_statement) => self.control_flow_if(if_statement),
            _ => todo!(),
        }
    }
    #[instrument(skip_all)]
    fn declare(&mut self, assignment: &Assignment) -> Result<()> {
        let Assignment { name, expr } = assignment;
        let val = self.eval_expr(expr)?;
        self.stack.push_val(name.deref().clone(), val);
        Ok(())
    }
    #[instrument(skip_all)]
    fn assign(&mut self, assignment: &Assignment) -> Result<()> {
        let Assignment { name, expr } = assignment;
        let val = self.eval_expr(expr)?;
        if !self.stack.reassign(name, val) {
            return Err(InterpreterError::UndeclaredAssignment {
                span: name.span.into_range(),
            });
        }
        Ok(())
    }
    #[instrument(skip_all)]
    pub fn eval_expr(&mut self, expr: &AST<Expr>) -> Result<Value> {
        let expr_span = expr.span.into_range();
        let get_i32 = |val: Value, span: SimpleSpan| {
            val.i32().ok_or(TypeError::Operator {
                span: expr_span.clone(),
                val_span: span.into_range(),
            })
        };

        match &**expr {
            &Expr::I32(int) => Ok(Value::I32(int)),
            Expr::Bool(bool) => Ok(Value::Bool(*bool)),
            Expr::Ident(name) => {
                let val = self.resolve_var(name, expr.span)?;
                Ok(val.clone())
            }
            Expr::Call(name, args) => {
                let name_span = name.span;

                if let Expr::Ident(name) = &***name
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
                        span: name_span.into_range(),
                    })
                } else {
                    let func = self.eval_expr(name)?;
                    match func {
                        Value::Func(ref func) => self.call(func, args),
                        Value::SleepyFunc(ref func) => {
                            self.create_sleepy(func, args)?;
                            Err(InterpreterError::NoReturn {
                                func_def_span: func.inner.span.into_range(),
                            })
                        }
                        _ => {
                            return Err(InterpreterError::TypeError(TypeError::CalledNonFunc {
                                span: name_span.into_range(),
                            }));
                        }
                    }
                }
            }
            Expr::Func(func) => {
                let ast::Func { params, body } = &**func;
                let value = Value::Func(Func {
                    params: params.iter().map(|par| par.name.clone()).collect(),
                    body: body.clone(),
                    span: func.span,
                });
                Ok(value)
            }
            Expr::SleepyFunc(sleepy) => {
                let value = Value::SleepyFunc(SleepyFunc {
                    inner: sleepy.clone(),
                });
                Ok(value)
            }
            Expr::BinaryOp(binop) => self.binary_op(binop),
            _ => todo!(),
        }
    }

    #[instrument(skip_all)]
    fn binary_op(&mut self, binop: &AST<BinaryOp>) -> Result<Value> {
        let lhs = self.eval_expr(&*binop.lhs)?;
        let rhs = self.eval_expr(&*binop.rhs)?;

        match (lhs, rhs) {
            (Value::I32(lhs), Value::I32(rhs)) => match &*binop.op {
                Op::Add | Op::Sub | Op::Mul | Op::Div => {
                    match &*binop.op {
                        Op::Add => Ok(lhs + rhs),
                        Op::Sub => Ok(lhs - rhs),
                        Op::Mul => Ok(lhs * rhs),
                        Op::Div => Ok(lhs / rhs),
                        _ => unreachable!(),
                    }
                }
                .map(Value::I32),
                Op::Ne | Op::Eq | Op::Gt | Op::Lt | Op::Ge | Op::Le => {
                    match &*binop.op {
                        Op::Ne => Ok(lhs != rhs),
                        Op::Eq => Ok(lhs == rhs),
                        Op::Gt => Ok(lhs > rhs),
                        Op::Lt => Ok(lhs < rhs),
                        Op::Ge => Ok(lhs >= rhs),
                        Op::Le => Ok(lhs <= rhs),
                        _ => unreachable!(),
                    }
                }
                .map(Value::Bool),
            },
            _ => todo!(),
        }
    }

    #[instrument(skip_all)]
    fn bind_func<'a, 'b>(&'a mut self, func: &'b Func, args: &'b [AST<Expr>]) -> Result<&'b Body> {
        if args.len() != func.params.len() {
            let starts = args.iter().map(|arg| arg.span.start);
            let ends = args.iter().map(|arg| arg.span.end);

            self.stack.pop_frame();
            return Err(InterpreterError::WrongArgCount {
                expected: func.params.len(),
                received: args.len(),
                func_def_span: func.span.into_range(),
                call_span: starts.min().unwrap_or_default()..ends.max().unwrap_or_default(),
            });
        }
        for (param, arg) in func.params.iter().zip(args.iter()) {
            self.declare(&Assignment {
                name: param.clone(),
                expr: arg.clone(),
            })?;
        }
        info!(?args, "Bound function call");
        Ok(&func.body)
    }
    #[instrument(skip_all)]
    fn call(&mut self, func: &Func, args: &[AST<Expr>]) -> Result<Value> {
        self.stack.push_frame();
        let bound_block = self.bind_func(func, args)?;
        for stmt in bound_block.statements.iter() {
            if let Some(value) = self.run_statement(stmt)? {
                self.stack.pop_frame();
                return Ok(value);
            }
        }
        self.stack.pop_frame();
        Err(InterpreterError::NoReturn {
            func_def_span: func.body.span.into_range(),
        })
    }

    #[instrument(skip_all)]
    fn create_sleepy(&mut self, func: &SleepyFunc, args: &[AST<Expr>]) -> Result<()> {
        let frame = args
            .iter()
            .map(|arg| self.eval_expr(arg))
            .process_results(|iter| {
                func.inner
                    .params
                    .iter()
                    .map(|p| p.name.node.clone())
                    .zip(iter)
                    .collect::<HashMap<_, _>>()
            })?;
        let sleepy = Sleepy::new(func.inner.body.clone(), frame);
        self.tasks.push(sleepy);

        Ok(())
    }

    #[instrument(skip_all)]
    fn resolve_var(&self, name: &str, span: SimpleSpan) -> Result<&Value> {
        self.stack
            .resolve(name)
            .ok_or_else(|| InterpreterError::UnresolvedVar {
                name: name.to_string(),
                span: span.into_range(),
            })
    }

    #[instrument(skip_all)]
    fn control_flow_if(&mut self, if_statement: &AST<If>) -> Result<Option<Value>> {
        let mut span = if_statement.span;
        let mut predicate = &if_statement.0;
        let mut body = &if_statement.1;
        let mut tail = if_statement.2.as_ref();

        loop {
            let pred_val =
                self.eval_expr(predicate)?
                    .bool()
                    .ok_or(TypeError::NonBoolPredicate {
                        span: span.into_range(),
                    })?;
            if pred_val {
                for stmt in body.statements.iter() {
                    let result = self.run_statement(stmt)?;
                    if result.is_some() {
                        return Ok(result);
                    }
                }
                break;
            } else {
                let Some(next) = &tail else {
                    return Ok(None);
                };
                span = next.span;
                if let Some(elseif) = next.else_if_ref() {
                    predicate = elseif.0;
                    body = elseif.1;
                    tail = elseif.2.as_ref().map(|tail| tail.as_ref());
                } else {
                    let body = next.else_variant_ref().unwrap();
                    for stmt in body.statements.iter() {
                        let result = self.run_statement(stmt)?;
                        if result.is_some() {
                            return Ok(result);
                        }
                    }
                    break;
                }
            }
        }
        Ok(None)
    }

    #[instrument(skip_all)]
    fn while_loop(&mut self, while_loop: &AST<While>) -> Result<Option<Value>> {
        while {
            let pred = self.eval_expr(&while_loop.predicate)?;
            pred.bool().ok_or(TypeError::NonBoolPredicate {
                span: while_loop.span.into_range(),
            })?
        } {
            self.stack.push_frame();
            for stmt in while_loop.body.statements.iter() {
                let result = self.run_statement(stmt)?;
                if result.is_some() {
                    self.stack.pop_frame();
                    return Ok(result);
                }
            }
            self.stack.pop_frame();
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use ariadne::sources;
    use parser::{
        ast::{Node, Program},
        parse,
    };
    use tracing::{info, instrument::WithSubscriber};
    use tracing_fluent_assertions::{AssertionRegistry, AssertionsLayer};
    use tracing_subscriber::{Registry, layer::SubscriberExt};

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
        interp.interpret(&program).unwrap();
        interp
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

    #[test_log::test]
    fn test_closure_capture() {
        let src = "x = 1; fn f(){x = x + 1; return x;} x = 2; print(f()); x = f();";

        let interp = run(src);
        let (name, val) = &interp.stack[0];
        assert_eq!(name, "x");
        assert_eq!(val, &Value::I32(2));
    }

    fn setup_trace_assertions() -> AssertionRegistry {
        let assertion_registry = AssertionRegistry::default();
        let base_subscriber = Registry::default();
        let subscriber = base_subscriber.with(AssertionsLayer::new(&assertion_registry));
        tracing::subscriber::set_global_default(subscriber).unwrap();
        assertion_registry
    }
}
