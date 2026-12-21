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
        if ch.is_ascii_digit() || (ch == '-' && chars.get(i + 1).is_some_and(char::is_ascii_digit))
        {
            let start_col = column;
            let mut value = String::new();
            if ch == '-' {
                value.push('-');
                i += 1;
                column += 1;
            }
            while i < chars.len() && chars[i].is_ascii_digit() {
                value.push(chars[i]);
                i += 1;
                column += 1;
            }
            if i < chars.len() && chars[i] == '.' {
                let dot_col = column;
                value.push('.');
                i += 1;
                column += 1;
                if i >= chars.len() || !chars[i].is_ascii_digit() {
                    return Err(CompileError {
                        stage: "tokenizer",
                        message: "expected digit after decimal point".to_string(),
                        line,
                        column: dot_col,
                    });
                }
                while i < chars.len() && chars[i].is_ascii_digit() {
                    value.push(chars[i]);
                    i += 1;
                    column += 1;
                }
            }
            if i < chars.len()
                && (chars[i] == '.'
                    || chars[i] == '-'
                    || chars[i].is_ascii_alphabetic()
                    || chars[i] == '_')
            {
                return Err(CompileError {
                    stage: "tokenizer",
                    message: format!("invalid numeric literal suffix '{}'", chars[i]),
                    line,
                    column,
                });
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
                    if esc == '\n' {
                        line += 1;
                        column = 1;
                    } else {
                        column += 1;
                    }
                    i += 1;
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

#[cfg(test)]
mod tests {
    use super::{tokenize, TokenKind};

    #[test]
    fn tokenizes_negative_decimal_strings_and_multiline_positions() {
        let toks = tokenize("(scale -3.5 \"a\\nb\\t\\\"\\\\\"\n  42)").unwrap();
        assert_eq!(toks[1].kind, TokenKind::Name);
        assert_eq!(toks[2].kind, TokenKind::Number);
        assert_eq!(toks[2].value, "-3.5");
        assert_eq!(toks[3].kind, TokenKind::String);
        assert_eq!(toks[3].value, "a\nb\t\"\\");
        assert_eq!(toks[4].line, 2);
        assert_eq!(toks[4].column, 3);

        let esc_nl = tokenize("\"a\\\nb\" 1").unwrap();
        assert_eq!((esc_nl[1].line, esc_nl[1].column), (2, 4));
    }

    #[test]
    fn reports_exact_locations_for_malformed_tokens() {
        let unclosed = tokenize("(say\n  \"oops)").unwrap_err();
        assert_eq!(
            (unclosed.stage, unclosed.line, unclosed.column),
            ("tokenizer", 2, 3)
        );

        let bad_esc = tokenize("\"abc\\").unwrap_err();
        assert_eq!(bad_esc.stage, "tokenizer");

        for bad_num in ["(f 1.2.3)", "(f 12.)", "(f 99abc)", "(f -)", "(f 12-3)"] {
            let err = tokenize(bad_num).unwrap_err();
            assert_eq!(
                err.stage, "tokenizer",
                "expected tokenizer error for {bad_num}"
            );
        }
    }
}
