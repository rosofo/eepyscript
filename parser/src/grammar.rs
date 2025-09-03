use crate::{
    ast::{AST, Node, NodeWeight},
    matcher::int,
    state::ParseState,
};

pub fn atom(state: &mut ParseState) -> Option<AST> {
    let tokens = state.try_consume(int)?;
    let s = state.slice(tokens[0].1.clone());
    let int = s.parse().ok()?;
    Some(AST::atom(int, tokens[0].1.clone()))
}
