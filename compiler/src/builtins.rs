use std::{collections::HashSet, sync::LazyLock};

use thiserror::Error;
use tracing::{debug, instrument};

use crate::memory::Value;

pub static BUILTINS: LazyLock<HashSet<&str>> = LazyLock::new(|| HashSet::from_iter(["print"]));

#[derive(Error, Debug)]
pub enum BuiltinError {
    #[error("Wrong number of arguments given, expected {0}")]
    Arity(usize),
    #[error("Unknown builtin")]
    UnknownBuiltin,
}

pub type Result<T> = std::result::Result<T, BuiltinError>;

#[instrument(skip(args))]
pub fn builtin<'a, 'b>(
    name: &'a str,
    args: impl IntoIterator<Item = &'b Value>,
) -> Result<Option<Value>> {
    match name {
        "print" => {
            let arg = args.into_iter().next().ok_or(BuiltinError::Arity(1))?;
            debug!(?arg);
            print(arg);
            Ok(None)
        }
        _ => Err(BuiltinError::UnknownBuiltin),
    }
}

pub fn print(val: &Value) {
    println!("{}", val);
}
