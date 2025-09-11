use std::io::Read;

use ariadne::sources;
use clap::Parser;
use clio::{Input, Output};
use parser::parse;
use tracing::Level;

#[derive(Parser)]
#[clap(name = "zzz")]
struct Options {
    /// Input file, use '-' for stdin
    #[clap(value_parser)]
    input: Input,

    /// Output file '-' for stdout
    #[clap(long, short, value_parser)]
    output: Output,

    #[clap(long, short, default_value = "false")]
    verbose: bool,
}

fn main() {
    let mut opts = Options::parse();

    tracing_subscriber::fmt()
        .with_max_level(if opts.verbose {
            Level::DEBUG
        } else {
            Level::WARN
        })
        .with_ansi(true)
        .init();

    let mut src = String::new();
    opts.input.read_to_string(&mut src).unwrap();
    let file_name = opts
        .input
        .path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string();
    let (parsed, reports) = parse(file_name.clone(), src.as_str());

    for report in reports {
        report
            .eprint(sources(vec![(file_name.clone(), src.as_str())]))
            .expect("failed to print errors");
    }
    let Some(program) = parsed else {
        panic!("Encountered error(s)");
    };
}
