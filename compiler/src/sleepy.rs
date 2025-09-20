use std::{collections::HashMap, ops::Range};

use parser::ast::{AST, Body, Statement};
use thiserror::Error;

use crate::{
    interpret::{Interpreter, Result},
    memory::{Stack, Value},
};

#[derive(Debug, Error)]
pub enum SleepyError {
    #[error("Sleepy func popped an empty frame from the stack while trying to sleep")]
    PopEmpty(Range<usize>),
}

#[derive(Debug, Clone)]
pub struct Sleepy {
    body: AST<Body>,
    counter: usize,
    frame: HashMap<String, Value>,
}

impl Sleepy {
    pub fn new(body: AST<Body>, frame: HashMap<String, Value>) -> Self {
        Self {
            body,
            frame,
            counter: 0,
        }
    }
    pub fn wake(&mut self, interpreter: &mut Interpreter) -> Result<()> {
        self.resume_frame(&mut interpreter.stack);

        for (i, stmt) in self.body.statements[self.counter..].iter().enumerate() {
            match &**stmt {
                Statement::Sleep(expr) => {
                    self.counter += i + 1;
                    self.save_frame(&mut interpreter.stack)?;
                    return Ok(());
                }
                stmt => {
                    interpreter.run_statement(stmt)?;
                }
            }
        }

        self.counter = 0;
        self.save_frame(&mut interpreter.stack)?;
        Ok(())
    }

    fn resume_frame(&mut self, stack: &mut Stack) {
        stack.push_frame();
        stack.extend(self.frame.drain());
    }
    fn save_frame(&mut self, stack: &mut Stack) -> Result<()> {
        self.frame.extend(
            stack
                .pop_frame()
                .ok_or(SleepyError::PopEmpty(self.body.span.into_range()))?,
        );
        Ok(())
    }
}
