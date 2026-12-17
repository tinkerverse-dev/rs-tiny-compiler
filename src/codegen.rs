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
