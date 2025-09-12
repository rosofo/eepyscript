use std::{collections::HashSet, sync::LazyLock};

use crate::memory::Value;

pub static BUILTINS: LazyLock<HashSet<&str>> = LazyLock::new(|| HashSet::from_iter(["print"]));

pub fn builtin(name: &str, args: &[Value]) -> Option<Value> {
    match name {
        "print" => print(&args[0]),
        _ => unreachable!(),
    }
    None
}

pub fn print(val: &Value) {
    println!("{}", val);
}
