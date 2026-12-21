use crate::parser::AstNode;
use crate::traverser::{traverse, Visitor};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CNode {
    Program(Vec<CNode>),
    ExpressionStatement(Box<CNode>),
    CallExpression {
        callee: String,
        arguments: Vec<CNode>,
    },
    NumberLiteral(String),
    StringLiteral(String),
}

struct TransformVisitor {
    call_stack: Vec<(String, Vec<CNode>, bool)>,
    top_level: Vec<CNode>,
}

impl TransformVisitor {
    fn push_arg(&mut self, arg: CNode) {
        if let Some((_, args, _)) = self.call_stack.last_mut() {
            args.push(arg);
        } else {
            self.top_level.push(arg);
        }
    }
}

impl Visitor for TransformVisitor {
    fn enter(&mut self, node: &AstNode, parent: Option<&AstNode>) {
        let top_level = !matches!(parent, Some(AstNode::CallExpression { .. }));
        match node {
            AstNode::NumberLiteral { value, .. } => {
                let lit = CNode::NumberLiteral(value.clone());
                self.push_arg(if top_level {
                    CNode::ExpressionStatement(Box::new(lit))
                } else {
                    lit
                });
            }
            AstNode::StringLiteral { value, .. } => {
                let lit = CNode::StringLiteral(value.clone());
                self.push_arg(if top_level {
                    CNode::ExpressionStatement(Box::new(lit))
                } else {
                    lit
                });
            }
            AstNode::CallExpression { name, .. } => {
                let wrap_stmt = !matches!(parent, Some(AstNode::CallExpression { .. }));
                self.call_stack.push((name.clone(), Vec::new(), wrap_stmt));
            }
            AstNode::Program(_) => {}
        }
    }

    fn exit(&mut self, node: &AstNode, _parent: Option<&AstNode>) {
        if matches!(node, AstNode::CallExpression { .. }) {
            if let Some((callee, arguments, wrap_stmt)) = self.call_stack.pop() {
                let call = CNode::CallExpression { callee, arguments };
                let emitted = if wrap_stmt {
                    CNode::ExpressionStatement(Box::new(call))
                } else {
                    call
                };
                self.push_arg(emitted);
            }
        }
    }
}

pub fn transform(ast: &AstNode) -> CNode {
    let mut visitor = TransformVisitor {
        call_stack: Vec::new(),
        top_level: Vec::new(),
    };
    traverse(ast, &mut visitor);
    CNode::Program(visitor.top_level)
}

#[cfg(test)]
mod tests {
    use super::{transform, CNode};
    use crate::parser::parse;
    use crate::tokenizer::tokenize;

    #[test]
    fn wraps_only_top_level_calls_in_expression_statements() {
        let ast = parse(&tokenize("(outer (inner 1))").unwrap()).unwrap();
        let c_ast = transform(&ast);
        assert_eq!(
            c_ast,
            CNode::Program(vec![CNode::ExpressionStatement(Box::new(
                CNode::CallExpression {
                    callee: "outer".to_string(),
                    arguments: vec![CNode::CallExpression {
                        callee: "inner".to_string(),
                        arguments: vec![CNode::NumberLiteral("1".to_string())],
                    }],
                }
            ))])
        );

        let lit_ast = parse(&tokenize("42 \"ok\"").unwrap()).unwrap();
        assert_eq!(
            transform(&lit_ast),
            CNode::Program(vec![
                CNode::ExpressionStatement(Box::new(CNode::NumberLiteral("42".to_string()))),
                CNode::ExpressionStatement(Box::new(CNode::StringLiteral("ok".to_string()))),
            ])
        );
    }
}
