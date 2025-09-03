use logos::Span;
use nary_tree::Tree;

pub type ParseTree<T> = Tree<Node<T>>;

#[derive(Debug)]
pub struct Node<T> {
    pub data: T,
    pub span: Span,
}
