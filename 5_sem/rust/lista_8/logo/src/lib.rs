pub mod error;
pub mod eval;
pub mod graphics;
pub mod syntax;

use crate::error::Result;
use crate::graphics::{Scene, SvgConfig};

pub fn execute(source: &str) -> Result<Scene> {
    execute_with_seed(source, None)
}

pub fn execute_with_seed(source: &str, seed: Option<u64>) -> Result<Scene> {
    let tokens = syntax::lexer::tokenize(source)?;
    let program = syntax::parser::parse(&tokens)?;
    eval::interpreter::run_with_seed(&program, seed)
}

pub fn render_svg(source: &str, config: &SvgConfig) -> Result<svg::Document> {
    render_svg_with_seed(source, config, None)
}

pub fn render_svg_with_seed(
    source: &str,
    config: &SvgConfig,
    seed: Option<u64>,
) -> Result<svg::Document> {
    let scene = execute_with_seed(source, seed)?;
    Ok(graphics::svg_export::to_document(&scene, config))
}
