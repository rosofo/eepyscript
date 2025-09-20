use crate::interpret::{InterpreterError, TypeError};
use ariadne::*;

pub fn report(file_name: String, src: &str, error: InterpreterError) {
    let msg = error.to_string();

    let report = match error {
        InterpreterError::UnresolvedVar { name, span } => {
            Report::build(ReportKind::Error, (file_name.clone(), span.clone()))
                .with_label(Label::new((file_name.clone(), span)).with_message(msg))
        }
        InterpreterError::BuiltinNoReturn { name, span } => {
            Report::build(ReportKind::Error, (file_name.clone(), span.clone()))
                .with_label(Label::new((file_name.clone(), span)).with_message(msg))
        }
        InterpreterError::BuiltinError(inner) => {
            Report::build(ReportKind::Error, (file_name.clone(), 0..1)).with_message(msg)
        }
        InterpreterError::WrongArgCount {
            expected,
            received,
            func_def_span,
            call_span,
        } => Report::build(ReportKind::Error, (file_name.clone(), call_span.clone()))
            .with_message(msg)
            .with_label(
                Label::new((file_name.clone(), call_span))
                    .with_message(format!("received {received} args")),
            )
            .with_label(
                Label::new((file_name.clone(), func_def_span))
                    .with_message(format!("expected {expected} args")),
            ),
        InterpreterError::TypeError(ty_err) => {
            let ty_msg = ty_err.to_string();
            match ty_err {
                TypeError::CalledNonFunc { span } => {
                    Report::build(ReportKind::Error, (file_name.clone(), span.clone()))
                        .with_label(Label::new((file_name.clone(), span)).with_message(ty_msg))
                }
                TypeError::NonBoolPredicate { span } => {
                    Report::build(ReportKind::Error, (file_name.clone(), span.clone()))
                        .with_label(Label::new((file_name.clone(), span)).with_message(ty_msg))
                }
                TypeError::Operator { span, val_span } => {
                    Report::build(ReportKind::Error, (file_name.clone(), span.clone()))
                        .with_label(
                            Label::new((file_name.clone(), span)).with_message("in the expression"),
                        )
                        .with_label(
                            Label::new((file_name.clone(), val_span))
                                .with_message("incompatible operand type"),
                        )
                        .with_message(ty_msg)
                }
            }
        }
        InterpreterError::NoReturn { func_def_span } => Report::build(
            ReportKind::Error,
            (file_name.clone(), func_def_span.clone()),
        )
        .with_label(Label::new((file_name.clone(), func_def_span)).with_message(msg)),
        InterpreterError::UndeclaredAssignment { span } => {
            Report::build(ReportKind::Error, (file_name.clone(), span.clone()))
                .with_label(Label::new((file_name.clone(), span)).with_message(msg))
        }
        InterpreterError::Sleepy(sleepy) => match sleepy {
            crate::sleepy::SleepyError::PopEmpty(span) => {
                Report::build(ReportKind::Error, (file_name.clone(), span.clone()))
                    .with_label(Label::new((file_name.clone(), span)).with_message(msg))
            }
        },
    };

    report.finish().eprint(sources([(file_name, src)])).unwrap();
}
