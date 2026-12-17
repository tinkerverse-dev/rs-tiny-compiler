use rs_tiny_compiler::compile;
use rs_tiny_compiler::tokenizer::{tokenize, TokenKind};

#[test]
fn compiles_nested_and_multiple_expressions_to_c() {
    let out = compile("(add 2 (subtract 4 2))").unwrap();
    assert_eq!(out, "add(2, subtract(4, 2));");

    let multi = compile("(mul 3 4)\n(add 1 2)").unwrap();
    assert_eq!(multi, "mul(3, 4);\nadd(1, 2);");
}

#[test]
fn preserves_escaped_strings_across_pipeline() {
    let out = compile(r#"(concat "hi \"world\"" "\n")"#).unwrap();
    assert_eq!(out, r#"concat("hi \"world\"", "\n");"#);
}

#[test]
fn tracks_accurate_line_and_column_positions() {
    let tokens = tokenize("(add 1\n  (sub 9 4))").unwrap();
    assert_eq!(tokens[0].line, 1);
    assert_eq!(tokens[0].column, 1);

    let sub_tok = tokens
        .iter()
        .find(|t| t.kind == TokenKind::Name && t.value == "sub")
        .unwrap();
    assert_eq!(sub_tok.line, 2);
    assert_eq!(sub_tok.column, 4);
}

#[test]
fn reports_line_and_column_on_syntax_errors() {
    let bad_tok = compile("(add\n  @)").unwrap_err();
    assert_eq!(bad_tok.stage, "tokenizer");
    assert_eq!(bad_tok.line, 2);
    assert_eq!(bad_tok.column, 3);

    let unclosed = compile("(add 1\n  (sub 2 3)").unwrap_err();
    assert_eq!(unclosed.stage, "parser");
    assert_eq!(unclosed.line, 1);
    assert_eq!(unclosed.column, 1);
}
