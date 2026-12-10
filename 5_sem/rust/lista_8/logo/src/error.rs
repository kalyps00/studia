use std::ops::Range;
use thiserror::Error;

pub type Span = Range<usize>;
pub type Result<T> = std::result::Result<T, LogoError>;

#[derive(Debug, Error)]
pub enum LogoError {
    #[error("lex error at {span:?}: '{lexeme}'")]
    Lex { span: Span, lexeme: String },

    #[error("parse error at {span:?}: {message}")]
    Parse { span: Span, message: String },

    #[error("parse error: {message}")]
    ParseEof { message: String },

    #[error("runtime error: {message}")]
    Runtime { message: String },

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
