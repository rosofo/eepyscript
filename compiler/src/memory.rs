use std::{
    collections::{HashMap, HashSet},
    ops::{Deref, DerefMut, Index, IndexMut},
};

use parser::ast;
use petgraph::graph::NodeIndex;
use variantly::Variantly;

#[derive(Debug, PartialEq, Variantly, Clone)]
pub enum Value {
    I32(i32),
    Func(Func),
}

#[derive(Debug, PartialEq, Clone)]
pub struct Func {
    pub params: Vec<String>,
    pub body: ast::Body,
}

#[derive(Debug, Default)]
pub struct Stack {
    frames: Vec<Frame>,
    values: Vec<Value>,
}

impl Stack {
    pub fn push_frame(&mut self) {
        let frame = Frame {
            start_index: self.values.len(),
        };
        self.frames.push(frame);
    }
    pub fn pop_frame(&mut self) -> Option<std::vec::Drain<'_, Value>> {
        let frame = self.frames.pop()?;
        let range = frame.start_index..;
        Some(self.values.drain(range))
    }
    pub fn push_val(&mut self, val: Value) -> usize {
        self.values.push(val);
        self.values.len() - 1
    }
}

impl Deref for Stack {
    type Target = [Value];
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
        stack.push_val(Value::I32(3));
        stack.push_frame();
        stack.push_val(Value::I32(4));

        assert_eq!(stack.values, vec![Value::I32(3), Value::I32(4)]);

        stack.pop_frame();
        assert_eq!(stack.values, vec![Value::I32(3)]);
    }
}
