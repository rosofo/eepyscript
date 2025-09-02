use logos::Span;
use nary_tree::Tree;

pub type ParseTree<T> = Tree<Node<T>>;

pub struct Node<T> {
    pub data: T,
    pub span: Span,
}
