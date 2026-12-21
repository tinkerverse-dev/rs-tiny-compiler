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

#[cfg(test)]
mod tests {
    use super::{traverse, Visitor};
    use crate::parser::{parse, AstNode};
    use crate::tokenizer::tokenize;

    struct Trace(Vec<String>);

    impl Visitor for Trace {
        fn enter(&mut self, node: &AstNode, _parent: Option<&AstNode>) {
            let tag = match node {
                AstNode::Program(_) => "enter:Program",
                AstNode::CallExpression { .. } => "enter:Call",
                AstNode::NumberLiteral { .. } => "enter:Num",
                AstNode::StringLiteral { .. } => "enter:Str",
            };
            self.0.push(tag.to_string());
        }

        fn exit(&mut self, node: &AstNode, _parent: Option<&AstNode>) {
            let tag = match node {
                AstNode::Program(_) => "exit:Program",
                AstNode::CallExpression { .. } => "exit:Call",
                AstNode::NumberLiteral { .. } => "exit:Num",
                AstNode::StringLiteral { .. } => "exit:Str",
            };
            self.0.push(tag.to_string());
        }
    }

    #[test]
    fn visits_nodes_in_depth_first_enter_exit_order() {
        let ast = parse(&tokenize("(f 1 \"x\")").unwrap()).unwrap();
        let mut trace = Trace(Vec::new());
        traverse(&ast, &mut trace);
        assert_eq!(
            trace.0,
            vec![
                "enter:Program",
                "enter:Call",
                "enter:Num",
                "exit:Num",
                "enter:Str",
                "exit:Str",
                "exit:Call",
                "exit:Program",
            ]
        );
    }
}
