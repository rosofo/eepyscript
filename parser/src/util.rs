use crate::ast::AST;
use crate::grammar::{EepyInput, EepyParser};

pub fn wrap<'src, I, T>(parser: impl EepyParser<'src, I, T>) -> impl EepyParser<'src, I, AST<T>>
where
    I: EepyInput<'src>,
{
    parser.map_with(|v, e| (v, e.span()).into())
}

pub trait AstParserExt<'src, I, T>: EepyParser<'src, I, T>
where
    I: EepyInput<'src>,
{
    fn ast(self) -> impl EepyParser<'src, I, AST<T>>;
}

impl<'src, P, I, T> AstParserExt<'src, I, T> for P
where
    P: EepyParser<'src, I, T>,
    I: EepyInput<'src>,
{
    fn ast(self) -> impl EepyParser<'src, I, AST<T>> {
        wrap(self)
    }
}
