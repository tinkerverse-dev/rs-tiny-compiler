use crate::parser::AstNode;

pub trait Visitor {
    fn enter(&mut self, _node: &AstNode, _parent: Option<&AstNode>) {}
    fn exit(&mut self, _node: &AstNode, _parent: Option<&AstNode>) {}
}

pub fn traverse<V: Visitor>(ast: &AstNode, visitor: &mut V) {
    traverse_node(ast, None, visitor);
}

fn traverse_node<V: Visitor>(node: &AstNode, parent: Option<&AstNode>, visitor: &mut V) {
    visitor.enter(node, parent);
    match node {
        AstNode::Program(body) => {
            for child in body {
                traverse_node(child, Some(node), visitor);
            }
        }
        AstNode::CallExpression { params, .. } => {
            for param in params {
                traverse_node(param, Some(node), visitor);
            }
        }
        AstNode::NumberLiteral { .. } | AstNode::StringLiteral { .. } => {}
    }
    visitor.exit(node, parent);
}
