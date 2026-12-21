use crate::transformer::CNode;

pub fn generate(node: &CNode) -> String {
    match node {
        CNode::Program(stmts) => stmts.iter().map(generate).collect::<Vec<_>>().join("\n"),
        CNode::ExpressionStatement(expr) => format!("{};", generate(expr)),
        CNode::CallExpression { callee, arguments } => {
            let args: Vec<String> = arguments.iter().map(generate).collect();
            format!("{callee}({})", args.join(", "))
        }
        CNode::NumberLiteral(n) => n.clone(),
        CNode::StringLiteral(s) => {
            let escaped = s
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
                .replace('\t', "\\t")
                .replace('\r', "\\r");
            format!("\"{escaped}\"")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::generate;
    use crate::transformer::CNode;

    #[test]
    fn generates_c_statements_with_escaped_string_literals() {
        let node = CNode::Program(vec![CNode::ExpressionStatement(Box::new(
            CNode::CallExpression {
                callee: "log".to_string(),
                arguments: vec![
                    CNode::StringLiteral("a\\b\"c\nd\te\rf".to_string()),
                    CNode::NumberLiteral("-42".to_string()),
                ],
            },
        ))]);
        assert_eq!(generate(&node), r#"log("a\\b\"c\nd\te\rf", -42);"#);
        assert_eq!(generate(&CNode::Program(vec![])), "");
    }
}
