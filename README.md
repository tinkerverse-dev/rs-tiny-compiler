# rs-tiny-compiler

[![CI](https://github.com/tinkerverse-dev/rs-tiny-compiler/actions/workflows/ci.yml/badge.svg)](https://github.com/tinkerverse-dev/rs-tiny-compiler/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A four-stage compiler written in pure Rust (`std` only, zero external crates) that transpiles Lisp-style S-expressions into C function call statements. It implements the classic four-stage compiler architecture: lexical tokenization with 1-based line/column tracking, recursive-descent AST parsing, visitor-driven AST traversal and transformation, and C code generation.

## Architecture

```text
  Lisp source: "(add 2 (subtract 4 2))"
         |
         v
  1. src/tokenizer.rs     Lexes (, ), numbers (-3.14), escaped strings, identifiers
         |                with 1-based (line, column) spans & CompileError diagnostics
         v
  2. src/parser.rs        Builds hierarchical AstNode::Program / CallExpression tree
         |
         v
  3. src/traverser.rs     Depth-first Visitor (enter / exit) traversal
     src/transformer.rs   Lowers top-level calls -> CNode::ExpressionStatement
         |                and nested calls -> CNode::CallExpression
         v
  4. src/codegen.rs       Emits C statements: "add(2, subtract(4, 2));"
```

## Module Layout

- `src/tokenizer.rs`: Scanner for parentheses, integer/negative/decimal numbers, escaped strings (`\"`, `\\`, `\n`, `\t`, `\r`), identifiers, and structured `CompileError` diagnostics
- `src/parser.rs`: Recursive-descent S-expression parser rejecting unclosed calls, empty parens `()`, stray closing parens, and non-identifier callees
- `src/traverser.rs`: Generic `Visitor` trait (`enter`/`exit`) and depth-first AST walker
- `src/transformer.rs`: Stack-based `TransformVisitor` lowering Lisp `AstNode` into C-like `CNode`
- `src/codegen.rs`: C statement serializer with lossless string literal escaping
- `src/lib.rs` & `src/main.rs`: `compile(&str)` library facade and CLI accepting either a positional argument or stdin
- `tests/integration.rs`: End-to-end pipeline, diagnostics, edge-case, and CLI tests

## Usage

```sh
cargo run -- "(add 2 (subtract 4 2))"
echo '(concat "hi \"world\"" "\n")' | cargo run
```

Example output:

```c
add(2, subtract(4, 2));
```

## Verification

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --verbose
```

## Design Trade-offs

- **Dedicated `CNode` IR over direct code emission**: Lowering `AstNode` to `CNode` via a `Visitor` separates syntactic analysis from target code formatting, matching the pedagogical compiler architecture at the cost of one extra intermediate tree allocation.
- **Explicit numeric validation**: Rejecting malformed literals like `1.2.3`, `12.`, and `99abc` in the tokenizer catches lexical typos immediately with accurate line/column diagnostics instead of deferring to downstream C compilation.
- **Scope limits**: Variables, infix operators, type annotations, and control-flow statements are intentionally omitted to keep the four compiler passes concise and easy to trace.

## Credits

This project is an independent Rust adaptation based on **The Super Tiny Compiler** by **Jamie Kyle**, originally licensed under **CC-BY-4.0**. See [NOTICE](NOTICE) for full attribution details.

## License

MIT License. See [LICENSE](LICENSE).
