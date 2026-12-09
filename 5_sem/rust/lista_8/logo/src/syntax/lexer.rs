use logos::Logos;

use crate::error::{LogoError, Result, Span};
use crate::syntax::token::{Spanned, Token};

fn is_unary_minus(source: &str, span: &Span, prev: Option<&Token>) -> bool {
    if prev.is_none_or(|t| t.is_infix() || matches!(t, Token::LBracket | Token::UnaryMinus)) {
        return true;
    }

    let bytes = source.as_bytes();
    let leading_ws = span.start == 0 || bytes[span.start - 1].is_ascii_whitespace();
    let trailing_ws = bytes
        .get(span.end)
        .is_none_or(|b| b.is_ascii_whitespace() || matches!(b, b';' | b']'));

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

    #[test]
    fn tokenizes_star_program_and_ignores_comments() {
        let src = "; komentarz\nto star\n  repeat 5 [ fd 100 rt 144 ]\nend\nclearscreen\nstar\n";
        let tokens: Vec<Token> = tokenize(src)
            .expect("lexer powinien zaakceptować poprawny program")
            .into_iter()
            .map(|t| t.node)
            .collect();

        assert_eq!(
            tokens,
            vec![
                Token::Word("to".into()),
                Token::Word("star".into()),
                Token::Word("repeat".into()),
                Token::Number(5.0),
                Token::LBracket,
                Token::Word("fd".into()),
                Token::Number(100.0),
                Token::Word("rt".into()),
                Token::Number(144.0),
                Token::RBracket,
                Token::Word("end".into()),
                Token::Word("clearscreen".into()),
                Token::Word("star".into()),
            ]
        );
    }

    #[test]
    fn tokenizes_variables_and_lists() {
        let src = "to square :length\n  repeat 4 [ fd :length rt 90 ]\nend\n";
        let tokens: Vec<Token> = tokenize(src)
            .expect("lexer powinien rozpoznać zmienne :length")
            .into_iter()
            .map(|t| t.node)
            .collect();

        assert_eq!(
            tokens,
            vec![
                Token::Word("to".into()),
                Token::Word("square".into()),
                Token::Var("length".into()),
                Token::Word("repeat".into()),
                Token::Number(4.0),
                Token::LBracket,
                Token::Word("fd".into()),
                Token::Var("length".into()),
                Token::Word("rt".into()),
                Token::Number(90.0),
                Token::RBracket,
                Token::Word("end".into()),
            ]
        );
    }

    #[test]
    fn tokenizes_quoted_words_and_arithmetic() {
        let src = r#"fd repcount * repcount / 30 label "Logo"#;
        let tokens: Vec<Token> = tokenize(src)
            .expect("lexer powinien rozpoznać operatory i literał słowny")
            .into_iter()
            .map(|t| t.node)
            .collect();

        assert_eq!(
            tokens,
            vec![
                Token::Word("fd".into()),
                Token::Word("repcount".into()),
                Token::Star,
                Token::Word("repcount".into()),
                Token::Slash,
                Token::Number(30.0),
                Token::Word("label".into()),
                Token::QuotedWord("Logo".into()),
            ]
        );
    }

    #[test]
    fn tokenizes_comparisons_and_compact_operators() {
        let src = "if :size < 5 [ forward :size/3 tree :size*2/3 ] <= >= <> = >";
        let tokens: Vec<Token> = tokenize(src)
            .expect("lexer powinien rozpoznać operatory porównania i zapis bez spacji")
            .into_iter()
            .map(|t| t.node)
            .collect();

        assert_eq!(
            tokens,
            vec![
                Token::Word("if".into()),
                Token::Var("size".into()),
                Token::Lt,
                Token::Number(5.0),
                Token::LBracket,
                Token::Word("forward".into()),
                Token::Var("size".into()),
                Token::Slash,
                Token::Number(3.0),
                Token::Word("tree".into()),
                Token::Var("size".into()),
                Token::Star,
                Token::Number(2.0),
                Token::Slash,
                Token::Number(3.0),
                Token::RBracket,
                Token::Le,
                Token::Ge,
                Token::Ne,
                Token::Eq,
                Token::Gt,
            ]
        );
    }

    #[test]
    fn tokenizes_floats_and_distinguishes_unary_from_binary_minus() {
        let src = "fern :size * 0.5 :sign * -1 fern :size - 1 :sign fd -10 fd 10-5 fd .5";
        let tokens: Vec<Token> = tokenize(src)
            .expect("lexer powinien odróżnić unarny i binarny minus oraz floaty")
            .into_iter()
            .map(|t| t.node)
            .collect();

        assert_eq!(
            tokens,
            vec![
                Token::Word("fern".into()),
                Token::Var("size".into()),
                Token::Star,
                Token::Number(0.5),
                Token::Var("sign".into()),
                Token::Star,
                Token::UnaryMinus,
                Token::Number(1.0),
                Token::Word("fern".into()),
                Token::Var("size".into()),
                Token::Minus,
                Token::Number(1.0),
                Token::Var("sign".into()),
                Token::Word("fd".into()),
                Token::UnaryMinus,
                Token::Number(10.0),
                Token::Word("fd".into()),
                Token::Number(10.0),
                Token::Minus,
                Token::Number(5.0),
                Token::Word("fd".into()),
                Token::Number(0.5),
            ]
        );
    }

    #[test]
    fn tokenizes_adjacent_unary_minus_arguments_and_double_negation() {
        let src = "fern 25 -1 fd --5 fd 10 - -5";
        let tokens: Vec<Token> = tokenize(src)
            .expect("lexer powinien obsłużyć -1 jako drugi argument oraz podwójną negację")
            .into_iter()
            .map(|t| t.node)
            .collect();

        assert_eq!(
            tokens,
            vec![
                Token::Word("fern".into()),
                Token::Number(25.0),
                Token::UnaryMinus,
                Token::Number(1.0),
                Token::Word("fd".into()),
                Token::UnaryMinus,
                Token::UnaryMinus,
                Token::Number(5.0),
                Token::Word("fd".into()),
                Token::Number(10.0),
                Token::Minus,
                Token::UnaryMinus,
                Token::Number(5.0),
            ]
        );
    }
}
