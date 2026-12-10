use logos::Logos;

use crate::error::{LogoError, Result, Span};
use crate::syntax::token::{Spanned, Token};

fn is_unary_minus(source: &str, span: &Span, prev: Option<&Token>) -> bool {
    if prev.is_none_or(|t| {
        t.is_infix() || matches!(t, Token::LBracket | Token::LParen | Token::UnaryMinus)
    }) {
        return true;
    }

    let bytes = source.as_bytes();
    let leading_ws = span.start == 0 || bytes[span.start - 1].is_ascii_whitespace();
    let trailing_ws = bytes
        .get(span.end)
        .is_none_or(|b| b.is_ascii_whitespace() || matches!(b, b';' | b']' | b')'));

    leading_ws && !trailing_ws
}

pub fn tokenize(source: &str) -> Result<Vec<Spanned<Token>>> {
    Token::lexer(source)
        .spanned()
        .try_fold(Vec::new(), |mut tokens, (res, span)| {
            let prev = tokens.last().map(|t: &Spanned<Token>| &t.node);
            let node = match res {
                Ok(Token::Minus) if is_unary_minus(source, &span, prev) => Token::UnaryMinus,
                Ok(tok) => tok,
                Err(()) => {
                    return Err(LogoError::Lex {
                        lexeme: source[span.clone()].to_string(),
                        span,
                    });
                }
            };
            tokens.push(Spanned::new(node, span));
            Ok(tokens)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use Token::*;

    fn lex(src: &str) -> Vec<Token> {
        tokenize(src).unwrap().into_iter().map(|t| t.node).collect()
    }

    #[test]
    fn tokenizes_star_program_and_ignores_comments() {
        assert_eq!(
            lex("; comment\nto star\n  repeat 5 [ fd 100 rt 144 ]\nend\nclearscreen\nstar\n"),
            vec![
                Word("to".into()),
                Word("star".into()),
                Word("repeat".into()),
                Number(5.0),
                LBracket,
                Word("fd".into()),
                Number(100.0),
                Word("rt".into()),
                Number(144.0),
                RBracket,
                Word("end".into()),
                Word("clearscreen".into()),
                Word("star".into()),
            ]
        );
    }

    #[test]
    fn tokenizes_variables_quoted_words_and_operators() {
        assert_eq!(
            lex(r#"to sq :x if :x < 5 [ fd :x/2 label "Logo ] end <= >= <> = >"#),
            vec![
                Word("to".into()),
                Word("sq".into()),
                Var("x".into()),
                Word("if".into()),
                Var("x".into()),
                Lt,
                Number(5.0),
                LBracket,
                Word("fd".into()),
                Var("x".into()),
                Slash,
                Number(2.0),
                Word("label".into()),
                QuotedWord("Logo".into()),
                RBracket,
                Word("end".into()),
                Le,
                Ge,
                Ne,
                Eq,
                Gt,
            ]
        );
    }

    #[test]
    fn tokenizes_floats_and_unary_vs_binary_minus() {
        assert_eq!(
            lex(
                "fern :s * 0.5 :sign * -1 fern :s - 1 :sign fd -10 fd 10-5 fd .5 fd --5 fd 10 - -5"
            ),
            vec![
                Word("fern".into()),
                Var("s".into()),
                Star,
                Number(0.5),
                Var("sign".into()),
                Star,
                UnaryMinus,
                Number(1.0),
                Word("fern".into()),
                Var("s".into()),
                Minus,
                Number(1.0),
                Var("sign".into()),
                Word("fd".into()),
                UnaryMinus,
                Number(10.0),
                Word("fd".into()),
                Number(10.0),
                Minus,
                Number(5.0),
                Word("fd".into()),
                Number(0.5),
                Word("fd".into()),
                UnaryMinus,
                UnaryMinus,
                Number(5.0),
                Word("fd".into()),
                Number(10.0),
                Minus,
                UnaryMinus,
                Number(5.0),
            ]
        );
    }
}
