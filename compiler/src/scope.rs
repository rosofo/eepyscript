use std::collections::HashMap;

use parser::ast::Expr;

pub struct Scope {
    variables: HashMap<String, Expr>,
}

impl Scope {
    pub fn add(&mut self, var: String, expr: Expr) {
        self.variables.insert(var, expr);
    }
}
