use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    ParenOpen,
    ParenClose,
    Number,
    String,
    Name,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub value: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileError {
    pub stage: &'static str,
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{} {}:{}: {}]",
            self.stage, self.line, self.column, self.message
        )
    }
}

impl std::error::Error for CompileError {}

/// Tokenizes Lisp S-expressions while tracking 1-based line and column offsets.
pub fn tokenize(input: &str) -> Result<Vec<Token>, CompileError> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut line = 1usize;
    let mut column = 1usize;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '\n' {
            i += 1;
            line += 1;
            column = 1;
            continue;
        }
        if ch.is_whitespace() {
            i += 1;
            column += 1;
            continue;
        }
        if ch == '(' {
            tokens.push(Token {
                kind: TokenKind::ParenOpen,
                value: "(".to_string(),
                line,
                column,
            });
            i += 1;
            column += 1;
            continue;
        }
        if ch == ')' {
            tokens.push(Token {
                kind: TokenKind::ParenClose,
                value: ")".to_string(),
                line,
                column,
            });
            i += 1;
            column += 1;
            continue;
        }
        if ch.is_ascii_digit() {
            let start_col = column;
            let mut value = String::new();
            while i < chars.len() && chars[i].is_ascii_digit() {
                value.push(chars[i]);
                i += 1;
                column += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Number,
                value,
                line,
                column: start_col,
            });
            continue;
        }
        if ch == '"' {
            let start_line = line;
            let start_col = column;
            i += 1;
            column += 1;
            let mut value = String::new();
            let mut closed = false;
            while i < chars.len() {
                let c = chars[i];
                if c == '"' {
                    i += 1;
                    column += 1;
                    closed = true;
                    break;
                }
                if c == '\\' {
                    i += 1;
                    column += 1;
                    if i >= chars.len() {
                        return Err(CompileError {
                            stage: "tokenizer",
                            message: "unterminated escape in string literal".to_string(),
                            line,
                            column,
                        });
                    }
                    let esc = chars[i];
                    match esc {
                        'n' => value.push('\n'),
                        't' => value.push('\t'),
                        'r' => value.push('\r'),
                        '"' => value.push('"'),
                        '\\' => value.push('\\'),
                        other => value.push(other),
                    }
                    i += 1;
                    column += 1;
                    continue;
                }
                if c == '\n' {
                    line += 1;
                    column = 1;
                } else {
                    column += 1;
                }
                value.push(c);
                i += 1;
            }
            if !closed {
                return Err(CompileError {
                    stage: "tokenizer",
                    message: "unterminated string literal".to_string(),
                    line: start_line,
                    column: start_col,
                });
            }
            tokens.push(Token {
                kind: TokenKind::String,
                value,
                line: start_line,
                column: start_col,
            });
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start_col = column;
            let mut value = String::new();
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                value.push(chars[i]);
                i += 1;
                column += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Name,
                value,
                line,
                column: start_col,
            });
            continue;
        }
        return Err(CompileError {
            stage: "tokenizer",
            message: format!("unexpected character '{ch}'"),
            line,
            column,
        });
    }

    Ok(tokens)
}
