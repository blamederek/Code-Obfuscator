pub mod ast;
pub mod bridge;
pub mod codegen;
pub mod error;
pub mod lexer;
pub mod metrics;
pub mod parser;
pub mod passes;
pub mod token;

pub use ast::Program;
pub use error::Diagnostic;
pub use lexer::Lexer;
pub use parser::Parser;

pub fn parse(source: &str) -> Result<Program, Diagnostic> {
    let tokens = Lexer::new(source).tokenize()?;
    Parser::new(tokens).parse_program()
}
