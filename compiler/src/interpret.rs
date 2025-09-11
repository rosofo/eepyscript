use std::collections::HashMap;

use parser::ast::{self, Assignment, Body, Expr, Node, Program, Statement};
use petgraph::graph::NodeIndex;
use tracing::{Level, info, instrument, span};

use crate::{
    memory::{self, Func, Stack, Value},
    resolution::{self, ResolutionGraph},
};

#[derive(Debug)]
pub struct Interpreter {
    stack: Stack,
    stack_map: HashMap<NodeIndex, usize>,
    res_graph: ResolutionGraph,
    global_scope: NodeIndex,
}
impl Default for Interpreter {
    fn default() -> Self {
        let mut res_graph = ResolutionGraph::default();
        let global_scope = res_graph.add_scope();
        let mut stack = Stack::default();
        stack.push_frame();

        Self {
            stack,
            stack_map: Default::default(),
            res_graph,
            global_scope,
        }
    }
}

impl Interpreter {
    #[instrument(skip_all)]
    pub fn interpret(&mut self, program: &Program) -> i32 {
        for node in program.0.iter() {
            match node {
                &Node::Statement(ref stmt) => {
                    self.run_statement(self.global_scope, stmt);
                }
            }
        }

        0
    }
    #[instrument(skip_all)]
    fn run_statement(&mut self, scope: NodeIndex, stmt: &Statement) -> Option<Value> {
        info!(?stmt, "running statement");
        match stmt {
            parser::ast::Statement::Assignment(assignment) => self.assign(scope, assignment),
            parser::ast::Statement::Return(ret_expr) => {
                let val = self.eval_expr(scope, ret_expr);
                self.stack.pop_frame();
                return Some(val);
            }
            parser::ast::Statement::Expr(expr) => {
                self.eval_expr(scope, expr);
            }
        }
        None
    }
    #[instrument(skip_all)]
    fn assign(&mut self, scope: NodeIndex, assignment: &Assignment) {
        let Assignment { name, expr } = assignment;
        let val = self.eval_expr(scope, expr);
        let val_idx = self.stack.push_val(val);
        let (var_node, val_node) =
            self.res_graph
                .add_assignment(scope, name.clone(), resolution::Value::Opaque);
        info!("added {var_node:?}={name}, {val_node:?}=value");
        self.stack_map.insert(val_node, val_idx);
        info!("inserted to stack_map {val_node:?}={val_idx}");
    }
    #[instrument(skip_all)]
    fn eval_expr(&mut self, scope: NodeIndex, expr: &Expr) -> Value {
        match expr {
            &Expr::I32(int) => Value::I32(int),
            &Expr::Ident(ref name) => {
                let val = self.resolve_var(scope, name);
                val.clone()
            }
            &Expr::Call(ref name, ref args) => {
                let Value::Func(ref func) = self.eval_expr(scope, &*name) else {
                    panic!()
                };
                self.call(scope, func, args)
            }
            &Expr::Func(ast::Func(ref params, ref body)) => {
                let value = Value::Func(Func {
                    params: params.iter().map(|par| par.name.clone()).collect(),
                    body: body.clone(),
                });
                value
            }
            &Expr::Add(ref a, ref b) => Value::I32(
                self.eval_expr(scope, a).i32().unwrap() + self.eval_expr(scope, b).i32().unwrap(),
            ),
            &Expr::Sub(ref a, ref b) => Value::I32(
                self.eval_expr(scope, a).i32().unwrap() - self.eval_expr(scope, b).i32().unwrap(),
            ),
            &Expr::Mul(ref a, ref b) => Value::I32(
                self.eval_expr(scope, a).i32().unwrap() * self.eval_expr(scope, b).i32().unwrap(),
            ),
            &Expr::Div(ref a, ref b) => Value::I32(
                self.eval_expr(scope, a).i32().unwrap() / self.eval_expr(scope, b).i32().unwrap(),
            ),
        }
    }

    #[instrument(skip_all)]
    fn bind_func<'a, 'b>(
        &'a mut self,
        scope: NodeIndex,
        func: &'b Func,
        args: &'b [Expr],
    ) -> (NodeIndex, &'b Body) {
        self.stack.push_frame();
        let scope = self.res_graph.add_child_scope(scope);
        for (param, arg) in func.params.iter().zip(args.iter()) {
            self.assign(
                scope,
                &Assignment {
                    name: param.clone(),
                    expr: arg.clone(),
                },
            )
        }
        info!(?args, "Bound function call");
        (scope, &func.body)
    }
    #[instrument(skip_all)]
    fn call(&mut self, scope: NodeIndex, func: &Func, args: &[Expr]) -> Value {
        let (scope, bound_block) = self.bind_func(scope, func, args);
        for stmt in bound_block.statements.iter() {
            if let Some(value) = self.run_statement(scope, stmt) {
                return value;
            }
        }
        panic!();
    }

    #[instrument(skip_all)]
    fn resolve_var(&self, scope: NodeIndex, name: &str) -> &Value {
        let val_node = self.res_graph.resolve_var(scope, name).unwrap();
        let val_idx = self.stack_map.get(&val_node).unwrap();
        &self.stack[*val_idx]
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

        assert_eq!(interp.stack[0], Value::I32(1));
    }
    #[test_log::test]
    fn test_def_func_and_call() {
        let src = "fn f(x, y) {return x + y;} f(1, 2);";
        let interp = run(src);
        dbg!(&interp);
    }
}
