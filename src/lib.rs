pub mod codegen;
pub mod parser;
pub mod tokenizer;
pub mod transformer;
pub mod traverser;

use tokenizer::CompileError;

/// Compiles Lisp-like S-expressions into C statements.
pub fn compile(input: &str) -> Result<String, CompileError> {
    let tokens = tokenizer::tokenize(input)?;
    let ast = parser::parse(&tokens)?;
    let c_ast = transformer::transform(&ast);
    Ok(codegen::generate(&c_ast))
}
