use parser::ast::Expr;
use petgraph::{
    graph::{DiGraph, NodeIndex},
    prelude::*,
    visit::{
        self, EdgeRef, FilterNode, GraphRef, IntoNeighbors, IntoNodeReferences, NodeIndexable,
        NodeRef, VisitMap, Visitable, Walker, WalkerIter,
    },
};
use variantly::Variantly;

#[derive(Debug, Variantly)]
pub enum NodeWeight {
    Var(String),
    Value(Value),
    Scope,
}

#[derive(Debug, Variantly)]
pub enum Value {
    Opaque,
    Var(String),
}
#[derive(Debug, Variantly)]
pub enum EdgeWeight {
    Ref,
    Inside,
    Parent,
}

#[derive(Default, Debug)]
pub struct ResolutionGraph {
    graph: DiGraph<NodeWeight, EdgeWeight>,
}

impl ResolutionGraph {
    pub fn new() -> Self {
        Self {
            graph: Default::default(),
        }
    }

    pub fn add_scope(&mut self) -> NodeIndex {
        self.graph.add_node(NodeWeight::Scope)
    }
    pub fn add_child_scope(&mut self, parent: NodeIndex) -> NodeIndex {
        let child = self.graph.add_node(NodeWeight::Scope);
        self.graph.add_edge(parent, child, EdgeWeight::Parent);
        child
    }
    pub fn scope_hierarchy(&self, scope_node: NodeIndex) -> impl Iterator<Item = NodeIndex> {
        ScopeParents::new(&self.graph, scope_node).iter(self)
    }

    pub fn add_assignment(
        &mut self,
        scope_node: NodeIndex,
        name: String,
        value: Value,
    ) -> (NodeIndex, NodeIndex) {
        let expr_node = self.graph.add_node(NodeWeight::Value(value));
        let var_node = self.graph.add_node(NodeWeight::Var(name));
        self.graph.add_edge(var_node, expr_node, EdgeWeight::Ref);
        self.graph
            .add_edge(var_node, scope_node, EdgeWeight::Inside);
        self.graph
            .add_edge(expr_node, scope_node, EdgeWeight::Inside);
        (var_node, expr_node)
    }

    pub fn resolve_var(&self, scope_node: NodeIndex, name: &str) -> Option<NodeIndex> {
        let mut current_node = self.find_var_node(scope_node, name)?;
        loop {
            let target = self.value(current_node)?;
            current_node = target;
            if !self.node_type(target)?.is_var() {
                break;
            }
        }
        Some(current_node)
    }

    pub fn node_type(&self, node: NodeIndex) -> Option<&NodeWeight> {
        self.graph.node_weight(node)
    }

    pub fn value(&self, var_node: NodeIndex) -> Option<NodeIndex> {
        let edge = self
            .graph
            .edges_directed(var_node, Direction::Outgoing)
            .find(|edge| edge.weight().is_ref())?;
        Some(edge.target())
    }

    pub fn scope_contents(&self, scope: NodeIndex) -> impl Iterator<Item = NodeIndex> {
        self.graph
            .edges_directed(scope, petgraph::Direction::Incoming)
            .filter(|edge| edge.weight().is_inside())
            .map(|edge| edge.source())
    }

    pub fn find_var_node(&self, scope_node: NodeIndex, name: &str) -> Option<NodeIndex> {
        let mut current_node: Option<NodeIndex> = None;
        let ancestors = ScopeParents::new(&self.graph, scope_node).iter(self);
        for scope in ancestors {
            let contents = self.scope_contents(scope);
            for node in contents {
                if let Some(var_name) = self.graph.node_weight(node)?.var_ref()
                    && var_name == name
                {
                    current_node = Some(node);
                }
            }
        }
        current_node
    }
}

pub struct ScopeParents<VM> {
    stack: Vec<NodeIndex>,
    discovered: VM,
}

impl<VM: VisitMap<NodeIndex>> ScopeParents<VM> {
    pub fn new<G: GraphRef + Visitable<NodeId = NodeIndex, Map = VM>>(
        graph: G,
        scope_node: NodeIndex,
    ) -> Self {
        Self {
            stack: vec![scope_node],
            discovered: graph.visit_map(),
        }
    }
    pub fn next(&mut self, graph: &ResolutionGraph) -> Option<NodeIndex> {
        while let Some(node) = self.stack.pop() {
            if self.discovered.visit(node) {
                for edge in graph
                    .graph
                    .edges_directed(node, Direction::Incoming)
                    .filter(|edge| edge.weight().is_parent())
                {
                    if !self.discovered.is_visited(&edge.source()) {
                        self.stack.push(edge.source());
                    }
                }
                return Some(node);
            }
        }
        None
    }
}

impl<VM: VisitMap<NodeIndex>> Walker<&ResolutionGraph> for ScopeParents<VM> {
    type Item = NodeIndex;
    fn walk_next(&mut self, context: &ResolutionGraph) -> Option<Self::Item> {
        self.next(context)
    }
}

#[cfg(test)]
mod tests {
    use petgraph::graph::NodeIndex;

    use crate::resolution::{NodeWeight, ResolutionGraph, Value};

    #[test]
    fn test_assigning() {
        let mut g = ResolutionGraph::default();
        let global = g.add_scope();
        let inner = g.add_child_scope(global);
        g.add_assignment(global, "x".to_string(), Value::Opaque);
    }
    #[test]
    fn test_getting_scopes() {
        let mut g = ResolutionGraph::default();
        let global = g.add_scope();
        let inner = g.add_child_scope(global);
        let scopes = g.scope_hierarchy(inner).collect::<Vec<_>>();
        assert_eq!(scopes, vec![NodeIndex::from(1), NodeIndex::from(0)]);
    }

    #[test]
    fn test_finding_var() {
        let mut g = ResolutionGraph::default();
        let global = g.add_scope();
        let inner = g.add_child_scope(global);
        g.add_assignment(global, "x".to_string(), Value::Opaque);
        let var_node = g.find_var_node(inner, "x");
        assert!(var_node.is_some());
    }
    #[test]
    fn test_resolving() {
        let mut g = ResolutionGraph::default();
        let global = g.add_scope();
        let inner = g.add_child_scope(global);
        let (_var_node, val_node) = g.add_assignment(global, "x".to_string(), Value::Opaque);
        let resolved_node = g.resolve_var(inner, "x");

        assert_eq!(resolved_node, Some(val_node));
        assert!(
            g.graph
                .node_weight(resolved_node.unwrap())
                .unwrap()
                .is_value()
        );
    }
}
