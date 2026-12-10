use logos::Logos;

use crate::error::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct Spanned<T> {
    pub node: T,
    pub span: Span,
}

impl<T> Spanned<T> {
    pub fn new(node: T, span: Span) -> Self {
        Self { node, span }
    }
}

#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(skip r"[ \t\r\n]+")]
#[logos(skip r";[^\n]*")]
pub enum Token {
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("?")]
    Question,
    #[token("<=")]
    Le,
    #[token(">=")]
    Ge,
    #[token("<>")]
    Ne,
    #[token("<")]
    Lt,
    #[token(">")]
    Gt,
    #[token("=")]
    Eq,
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    UnaryMinus,
    #[token("*")]
    Star,
    #[token("/")]
    Slash,
    #[regex(r"([0-9]+(\.[0-9]+)?|\.[0-9]+)", |lex| lex.slice().parse::<f64>().ok())]
    Number(f64),
    #[regex(r#""[^ \t\r\n\[\]\(\);]*"#, |lex| lex.slice()[1..].to_string())]
    QuotedWord(String),
    #[regex(r":[A-Za-z_][A-Za-z0-9_?]*", |lex| lex.slice()[1..].to_string())]
    Var(String),
    #[regex(r"[A-Za-z_][A-Za-z0-9_?]*", |lex| lex.slice().to_string())]
    Word(String),
}

impl Token {
    pub fn is_infix(&self) -> bool {
        matches!(
            self,
            Self::Plus
                | Self::Minus
                | Self::Star
                | Self::Slash
                | Self::Lt
                | Self::Gt
                | Self::Eq
                | Self::Le
                | Self::Ge
                | Self::Ne
        )
    }
}
