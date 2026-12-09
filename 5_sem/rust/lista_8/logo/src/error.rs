use std::ops::Range;
use thiserror::Error;

pub type Span = Range<usize>;
pub type Result<T> = std::result::Result<T, LogoError>;

#[derive(Debug, Error)]
pub enum LogoError {
    #[error("błąd leksykalny na pozycji {span:?}: nieoczekiwany fragment '{lexeme}'")]
    Lex { span: Span, lexeme: String },

    #[error("błąd parsowania na pozycji {span:?}: {message}")]
    Parse { span: Span, message: String },

    #[error("błąd parsowania: {message}")]
    ParseEof { message: String },

    #[error("błąd wykonania: {message}")]
    Runtime { message: String },

    #[error("błąd wejścia/wyjścia: {0}")]
    Io(#[from] std::io::Error),
}
