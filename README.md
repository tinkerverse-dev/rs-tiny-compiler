# rs-tiny-compiler

A four-stage compiler implemented in pure Rust that transforms Lisp-style S-expressions into C function call statements. It mirrors the canonical four-stage compiler pipeline: lexical tokenization with line/column tracking, AST parsing, visitor-based tree traversal and transformation, and C code generation.

## Pipeline Stages

1. **Tokenizer (`src/tokenizer.rs`)**: Converts source text into typed tokens (`ParenOpen`, `ParenClose`, `Number`, `String`, `Name`) with 1-based line and column metadata and escape-sequence handling (`\"`, `\\`, `\n`, `\t`).
2. **Parser (`src/parser.rs`)**: Builds a hierarchical Lisp `AstNode` tree with structured `CompileError` line/column reporting.
3. **Traverser & Transformer (`src/traverser.rs`, `src/transformer.rs`)**: Walks the Lisp AST using a `Visitor` trait (`enter` / `exit`) and lowers call expressions into a C-like AST (`ExpressionStatement`, `CallExpression`, `Identifier`, literals).
4. **Code Generator (`src/codegen.rs`)**: Serializes the transformed AST into formatted C statements.

## Example

Input Lisp expression:
```lisp
(add 2 (subtract 4 2))
```

Generated C output:
```c
add(2, subtract(4, 2));
```

## Running and Testing

```sh
cargo run -- "(add 2 (subtract 4 2))"
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --verbose
```

## Credits

This project is a Rust adaptation based on **The Super Tiny Compiler** by **Jamie Kyle**, originally licensed under **CC-BY-4.0**. See `NOTICE` for full attribution details.

## License

MIT
