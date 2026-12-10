pub mod error;
pub mod eval;
pub mod graphics;
pub mod syntax;

use crate::error::Result;
pub use crate::eval::interpreter::EvalResult;
use crate::graphics::Scene;

pub fn execute_full(source: &str) -> Result<EvalResult> {
    execute_full_with_seed(source, None)
}

pub fn execute_full_with_seed(source: &str, seed: Option<u64>) -> Result<EvalResult> {
    let tokens = syntax::lexer::tokenize(source)?;
    let program = syntax::parser::parse(&tokens)?;
    eval::interpreter::run(&program, seed)
}

pub fn execute(source: &str) -> Result<Scene> {
    Ok(execute_full(source)?.scene)
}

pub fn execute_with_seed(source: &str, seed: Option<u64>) -> Result<Scene> {
    Ok(execute_full_with_seed(source, seed)?.scene)
}
