use crate::tokenizer::{CompileError, Token, TokenKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AstNode {
    Program(Vec<AstNode>),
    NumberLiteral {
        value: String,
        line: usize,
        column: usize,
    },
    StringLiteral {
        value: String,
        line: usize,
        column: usize,
    },
    CallExpression {
        name: String,
        params: Vec<AstNode>,
        line: usize,
        column: usize,
    },
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn walk(&mut self) -> Result<AstNode, CompileError> {
        let tok = self.tokens.get(self.pos).ok_or(CompileError {
            stage: "parser",
            message: "unexpected end of token stream".to_string(),
            line: 1,
            column: 1,
        })?;

        match tok.kind {
            TokenKind::Number => {
                self.pos += 1;
                Ok(AstNode::NumberLiteral {
                    value: tok.value.clone(),
                    line: tok.line,
                    column: tok.column,
                })
            }
            TokenKind::String => {
                self.pos += 1;
                Ok(AstNode::StringLiteral {
                    value: tok.value.clone(),
                    line: tok.line,
                    column: tok.column,
                })
            }
            TokenKind::ParenOpen => {
                let start_line = tok.line;
                let start_col = tok.column;
                self.pos += 1;
                let name_tok = self.tokens.get(self.pos).ok_or(CompileError {
                    stage: "parser",
                    message: "expected function name after '('".to_string(),
                    line: start_line,
                    column: start_col,
                })?;
                if name_tok.kind != TokenKind::Name {
                    return Err(CompileError {
                        stage: "parser",
                        message: format!("expected function name, found '{}'", name_tok.value),
                        line: name_tok.line,
                        column: name_tok.column,
                    });
                }
                let name = name_tok.value.clone();
                self.pos += 1;

                let mut params = Vec::new();
                loop {
                    let Some(next_tok) = self.tokens.get(self.pos) else {
                        return Err(CompileError {
                            stage: "parser",
                            message: "missing closing ')'".to_string(),
                            line: start_line,
                            column: start_col,
                        });
                    };
                    if next_tok.kind == TokenKind::ParenClose {
                        self.pos += 1;
                        break;
                    }
                    params.push(self.walk()?);
                }

                Ok(AstNode::CallExpression {
                    name,
                    params,
                    line: start_line,
                    column: start_col,
                })
            }
            TokenKind::ParenClose | TokenKind::Name => Err(CompileError {
                stage: "parser",
                message: format!("unexpected token '{}'", tok.value),
                line: tok.line,
                column: tok.column,
            }),
        }
    }
}

pub fn parse(tokens: &[Token]) -> Result<AstNode, CompileError> {
    let mut parser = Parser { tokens, pos: 0 };
    let mut body = Vec::new();
    while parser.pos < parser.tokens.len() {
        body.push(parser.walk()?);
    }
    Ok(AstNode::Program(body))
}
