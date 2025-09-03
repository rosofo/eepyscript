use logos::Span;
use petgraph::prelude::*;

#[derive(Debug)]
pub enum Node {
    I32(i32),
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug)]
pub struct NodeWeight {
    pub data: Node,
    pub span: Span,
}

#[derive(Debug)]
pub enum EdgeWeight {
    Op,
}

#[derive(Debug)]
pub struct AST {
    graph: DiGraph<NodeWeight, EdgeWeight>,
}

impl AST {
    pub fn new(graph: DiGraph<NodeWeight, EdgeWeight>) -> Self {
        Self { graph }
    }

    pub fn atom(int: i32, span: Span) -> Self {
        let mut ast = Self::default();
        ast.graph.add_node(NodeWeight {
            data: Node::I32(int),
            span,
        });
        ast
    }
}

impl Default for AST {
    fn default() -> Self {
        Self::new(DiGraph::new())
    }
}
