use std::io::Write;
use std::process::{Command, Stdio};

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

#[test]
fn compiles_empty_input_zero_arg_and_negative_decimal_literals() {
    assert_eq!(compile("").unwrap(), "");
    assert_eq!(compile("   \n\t ").unwrap(), "");
    assert_eq!(compile("(noop)").unwrap(), "noop();");
    assert_eq!(
        compile("(scale -3.14 (neg -7))").unwrap(),
        "scale(-3.14, neg(-7));"
    );
    assert_eq!(compile("42").unwrap(), "42;");
    assert_eq!(compile(r#""hi""#).unwrap(), r#""hi";"#);
    assert!(compile("(f 12-3)").is_err());
}

#[test]
fn cli_binary_compiles_arg_and_stdin_and_exits_nonzero_on_error() {
    let bin = env!("CARGO_BIN_EXE_rs-tiny-compiler");

    let arg_out = Command::new(bin).arg("(add 2 (sub 4 1))").output().unwrap();
    assert!(arg_out.status.success());
    assert_eq!(
        String::from_utf8(arg_out.stdout).unwrap().trim(),
        "add(2, sub(4, 1));"
    );

    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"(ping \"ok\")\n")
        .unwrap();
    let stdin_out = child.wait_with_output().unwrap();
    assert!(stdin_out.status.success());
    assert_eq!(
        String::from_utf8(stdin_out.stdout).unwrap().trim(),
        "ping(\"ok\");"
    );

    let err = Command::new(bin).arg("(add 1").output().unwrap();
    assert_eq!(err.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&err.stderr).contains("[parser 1:1:"));
}
