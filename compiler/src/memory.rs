use std::ops::Deref;

use chumsky::span::SimpleSpan;
use itertools::Itertools;
use parser::ast::{self, AST};
use variantly::Variantly;

use crate::sleepy::Sleepy;

#[derive(Debug, PartialEq, Variantly, Clone, derive_more::Display)]
pub enum Value {
    I32(i32),
    Bool(bool),
    Func(Func),
    SleepyFunc(SleepyFunc),
}

#[derive(Debug, PartialEq, Clone, derive_more::Display)]
#[display("fn({})", self.params.iter().map(|p| &**p).join(", "))]
pub struct Func {
    pub params: Vec<AST<String>>,
    pub body: AST<ast::Body>,
    pub span: SimpleSpan,
}
#[derive(Debug, PartialEq, Clone, derive_more::Display)]
#[display("sleepy fn({})", self.inner.params.iter().map(|p| &*p.name).join(", "))]
pub struct SleepyFunc {
    pub inner: AST<ast::SleepyFunc>,
}

#[derive(Debug, Default)]
pub struct Stack {
    frames: Vec<Frame>,
    values: Vec<(String, Value)>,
}

impl Stack {
    pub fn push_frame(&mut self) {
        let frame = Frame {
            start_index: self.values.len(),
        };
        self.frames.push(frame);
    }
    pub fn pop_frame(&mut self) -> Option<std::vec::Drain<'_, (String, Value)>> {
        let frame = self.frames.pop()?;
        let range = frame.start_index..;
        Some(self.values.drain(range))
    }
    pub fn push_val(&mut self, name: String, val: Value) -> usize {
        self.values.push((name, val));
        self.values.len() - 1
    }
    pub fn extend(&mut self, iter: impl IntoIterator<Item = (String, Value)>) -> usize {
        self.values.extend(iter.into_iter());
        self.values.len() - 1
    }

    pub fn resolve(&self, name: &str) -> Option<&Value> {
        Some(&self.iter().rfind(|(var, _)| var == name)?.1)
    }
    pub fn resolve_idx(&self, name: &str) -> Option<usize> {
        Some(
            self.iter()
                .enumerate()
                .rfind(|(_, (var, _))| var == name)?
                .0,
        )
    }

    pub fn reassign(&mut self, name: &str, val: Value) -> bool {
        let Some(idx) = self.resolve_idx(name) else {
            return false;
        };
        self.values[idx].1 = val;
        true
    }
}

impl Deref for Stack {
    type Target = [(String, Value)];
    fn deref(&self) -> &Self::Target {
        &self.values
    }
}

#[derive(Debug)]
pub struct Frame {
    start_index: usize,
}

#[cfg(test)]
mod tests {
    use crate::memory::{Stack, Value};

    #[test]
    fn test_basic() {
        let mut stack = Stack::default();
        stack.push_frame();
        stack.push_val("x".to_string(), Value::I32(3));
        stack.push_frame();
        stack.push_val("x".to_string(), Value::I32(4));

        assert_eq!(
            stack.values,
            vec![
                ("x".to_string(), Value::I32(3)),
                ("x".to_string(), Value::I32(4))
            ]
        );

        stack.pop_frame();
        assert_eq!(stack.values, vec![("x".to_string(), Value::I32(3)),]);
    }
    #[test]
    fn test_resolving() {
        let mut stack = Stack::default();
        stack.push_frame();
        stack.push_val("x".to_string(), Value::I32(3));
        stack.push_frame();
        stack.push_val("x".to_string(), Value::I32(4));

        assert_eq!(Some(&Value::I32(4)), stack.resolve("x"));

        stack.pop_frame();
        assert_eq!(Some(&Value::I32(3)), stack.resolve("x"));
    }
    #[test]
    fn test_reassign() {
        let mut stack = Stack::default();
        stack.push_frame();
        stack.push_val("x".to_string(), Value::I32(3));
        stack.push_frame();
        stack.reassign("x", Value::I32(4));

        assert_eq!(stack.len(), 1);
        assert_eq!(&stack[0].1, &Value::I32(4));
    }
}
