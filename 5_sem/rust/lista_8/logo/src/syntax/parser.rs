use std::collections::HashMap;
use unicase::UniCase;

use crate::error::{LogoError, Result, Span};
use crate::eval::builtins::{Builtin, builtin_arities, lookup_builtin};
use crate::eval::value::Value;
use crate::syntax::ast::{BinOp, Expr, ProcDef, Program, Stmt, UnaryOp};
use crate::syntax::token::{Spanned, Token};

pub fn parse(tokens: &[Spanned<Token>]) -> Result<Program> {
    let arities = collect_arities(tokens)?;
    let mut parser = Parser {
        tokens,
        pos: 0,
        arities,
    };
    parser.parse_program()
}

fn collect_arities(tokens: &[Spanned<Token>]) -> Result<HashMap<UniCase<String>, usize>> {
    let mut arities = builtin_arities();
    let mut i = 0;
    let mut bracket_depth = 0usize;

    while i < tokens.len() {
        match &tokens[i].node {
            Token::LBracket => {
                bracket_depth += 1;
                i += 1;
                continue;
            }
            Token::RBracket => {
                bracket_depth = bracket_depth.saturating_sub(1);
                i += 1;
                continue;
            }
            Token::Word(w) if bracket_depth == 0 && w.eq_ignore_ascii_case("to") => {}
            _ => {
                i += 1;
                continue;
            }
        }

        let name_tok = tokens.get(i + 1).ok_or_else(|| LogoError::ParseEof {
            message: "oczekiwano nazwy procedury po 'to'".into(),
        })?;
        let Token::Word(name) = &name_tok.node else {
            return Err(LogoError::Parse {
                span: name_tok.span.clone(),
                message: "nazwa procedury po 'to' musi być słowem".into(),
            });
        };

        let mut j = i + 2;
        let mut params = 0;
        while matches!(
            tokens.get(j),
            Some(Spanned {
                node: Token::Var(_),
                ..
            })
        ) {
            params += 1;
            j += 1;
        }

        arities.insert(UniCase::new(name.clone()), params);
        i = j;
    }

    Ok(arities)
}

struct Parser<'a> {
    tokens: &'a [Spanned<Token>],
    pos: usize,
    arities: HashMap<UniCase<String>, usize>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Spanned<Token>> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<&'a Spanned<Token>> {
        let tok = self.tokens.get(self.pos)?;
        self.pos += 1;
        Some(tok)
    }

    fn next_or_eof(&mut self, message: impl Into<String>) -> Result<&'a Spanned<Token>> {
        self.next().ok_or_else(|| LogoError::ParseEof {
            message: message.into(),
        })
    }

    fn expect_token(&mut self, expected: &Token, message: impl Into<String>) -> Result<()> {
        let msg = message.into();
        let tok = self.next_or_eof(msg.clone())?;
        if &tok.node != expected {
            return Err(LogoError::Parse {
                span: tok.span.clone(),
                message: format!("{msg}, otrzymano {:?}", tok.node),
            });
        }
        Ok(())
    }

    fn expect_word(&mut self, message: &str) -> Result<(String, Span)> {
        let tok = self.next_or_eof(message)?;
        let Token::Word(name) = &tok.node else {
            return Err(LogoError::Parse {
                span: tok.span.clone(),
                message: format!("{message}, otrzymano {:?}", tok.node),
            });
        };
        Ok((name.clone(), tok.span.clone()))
    }

    fn is_word(&self, expected: &str) -> bool {
        matches!(
            self.peek(),
            Some(Spanned { node: Token::Word(w), .. }) if w.eq_ignore_ascii_case(expected)
        )
    }

    fn at_token(&self, expected: &Token) -> bool {
        self.peek().is_some_and(|t| &t.node == expected)
    }

    fn parse_program(&mut self) -> Result<Program> {
        let mut procs = Vec::new();
        let mut body = Vec::new();
        while self.peek().is_some() {
            if self.is_word("to") {
                procs.push(self.parse_proc_def()?);
            } else {
                body.push(self.parse_stmt()?);
            }
        }
        Ok(Program { procs, body })
    }

    fn parse_proc_def(&mut self) -> Result<ProcDef> {
        self.next();
        let (name, _) = self.expect_word("oczekiwano nazwy procedury po 'to'")?;

        let mut params = Vec::new();
        while let Some(Spanned {
            node: Token::Var(param),
            ..
        }) = self.peek()
        {
            params.push(param.clone());
            self.next();
        }

        let mut body = Vec::new();
        while !self.is_word("end") {
            if self.peek().is_none() {
                return Err(LogoError::ParseEof {
                    message: format!("brak zamykającego 'end' dla procedury '{name}'"),
                });
            }
            body.push(self.parse_stmt()?);
        }
        self.next();

        Ok(ProcDef { name, params, body })
    }

    fn parse_stmt(&mut self) -> Result<Stmt> {
        let (name, span) = self.expect_word("oczekiwano nazwy komendy lub procedury")?;
        let args = self.parse_call_args(&name, &span)?;
        Ok(Stmt::Call { name, args })
    }

    fn parse_call_args(&mut self, name: &str, span: &Span) -> Result<Vec<Expr>> {
        let &arity = self
            .arities
            .get(&UniCase::new(name.to_string()))
            .ok_or_else(|| LogoError::Parse {
                span: span.clone(),
                message: format!("nieznana komenda lub procedura '{name}'"),
            })?;
        let takes_block = matches!(lookup_builtin(name), Some(Builtin::Repeat | Builtin::If));

        (0..arity)
            .map(|idx| {
                if takes_block && idx == 1 {
                    self.parse_block()
                } else {
                    self.parse_expr()
                }
            })
            .collect()
    }

    fn parse_block(&mut self) -> Result<Expr> {
        self.expect_token(&Token::LBracket, "oczekiwano bloku '['")?;
        let mut stmts = Vec::new();
        while !self.at_token(&Token::RBracket) {
            if self.peek().is_none() {
                return Err(LogoError::ParseEof {
                    message: "niedomknięty blok '[' (brak ']')".into(),
                });
            }
            stmts.push(self.parse_stmt()?);
        }
        self.next();
        Ok(Expr::Block(stmts))
    }

    fn parse_list(&mut self) -> Result<Vec<Value>> {
        let mut items = Vec::new();
        while !self.at_token(&Token::RBracket) {
            let tok = self.next_or_eof("niedomknięta lista '[' (brak ']')")?;
            let item = match &tok.node {
                Token::Number(n) => Value::Number(*n),
                Token::Word(w) => Value::Word(w.clone()),
                Token::QuotedWord(w) => Value::Word(format!("\"{w}")),
                Token::Var(v) => Value::Word(format!(":{v}")),
                Token::LBracket => Value::List(self.parse_list()?),
                Token::UnaryMinus => {
                    if let Some(Spanned {
                        node: Token::Number(n),
                        span: num_span,
                    }) = self.peek()
                        && tok.span.end == num_span.start
                    {
                        let neg = -*n;
                        self.next();
                        Value::Number(neg)
                    } else {
                        Value::Word("-".into())
                    }
                }
                Token::Plus
                | Token::Minus
                | Token::Star
                | Token::Slash
                | Token::Lt
                | Token::Gt
                | Token::Eq
                | Token::Le
                | Token::Ge
                | Token::Ne => Value::Word(
                    tok.node
                        .as_symbol_str()
                        .expect("każdy dopasowany token ma reprezentację tekstową")
                        .into(),
                ),
                Token::RBracket => unreachable!(),
            };
            items.push(item);
        }
        self.next();
        Ok(items)
    }

    fn parse_expr(&mut self) -> Result<Expr> {
        let left = self.parse_additive()?;
        let Some(op) = self.peek().and_then(|t| match t.node {
            Token::Lt => Some(BinOp::Lt),
            Token::Gt => Some(BinOp::Gt),
            Token::Eq => Some(BinOp::Eq),
            Token::Le => Some(BinOp::Le),
            Token::Ge => Some(BinOp::Ge),
            Token::Ne => Some(BinOp::Ne),
            _ => None,
        }) else {
            return Ok(left);
        };
        self.next();
        let right = self.parse_additive()?;
        Ok(Expr::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        })
    }

    fn parse_left_assoc(
        &mut self,
        next_level: fn(&mut Self) -> Result<Expr>,
        op_of: fn(&Token) -> Option<BinOp>,
    ) -> Result<Expr> {
        let mut left = next_level(self)?;
        while let Some(op) = self.peek().and_then(|t| op_of(&t.node)) {
            self.next();
            let right = next_level(self)?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr> {
        self.parse_left_assoc(Self::parse_multiplicative, |tok| match tok {
            Token::Plus => Some(BinOp::Add),
            Token::Minus => Some(BinOp::Sub),
            _ => None,
        })
    }

    fn parse_multiplicative(&mut self) -> Result<Expr> {
        self.parse_left_assoc(Self::parse_unary, |tok| match tok {
            Token::Star => Some(BinOp::Mul),
            Token::Slash => Some(BinOp::Div),
            _ => None,
        })
    }

    fn parse_unary(&mut self) -> Result<Expr> {
        if matches!(
            self.peek(),
            Some(Spanned {
                node: Token::UnaryMinus | Token::Minus,
                ..
            })
        ) {
            self.next();
            return Ok(Expr::Unary {
                op: UnaryOp::Neg,
                expr: Box::new(self.parse_unary()?),
            });
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr> {
        let tok = self.next_or_eof("oczekiwano argumentu wyrażenia")?;

        match &tok.node {
            Token::Number(n) => Ok(Expr::Number(*n)),
            Token::QuotedWord(w) => Ok(Expr::Word(w.clone())),
            Token::Var(v) => Ok(Expr::Var(v.clone())),
            Token::LBracket => Ok(Expr::List(self.parse_list()?)),
            Token::Word(name) => {
                let args = self.parse_call_args(name, &tok.span)?;
                Ok(Expr::Call {
                    name: name.clone(),
                    args,
                })
            }
            other => Err(LogoError::Parse {
                span: tok.span.clone(),
                message: format!("nieoczekiwany token w wyrażeniu: {other:?}"),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::lexer::tokenize;

    #[test]
    fn parses_unary_and_binary_minus_in_multi_arg_calls() {
        let src = r#"
to fern :size :sign
  rt 70 * :sign fern :size * 0.5 :sign * -1 lt 70 * :sign
  fern :size - 1 :sign
end
fern 25 -1
"#;
        let tokens = tokenize(src).expect("lexer");
        let program =
            parse(&tokens).expect("parser powinien sparsować wywołania z unarnym minusem");

        assert_eq!(program.procs.len(), 1);
        assert_eq!(program.procs[0].params, vec!["size", "sign"]);

        assert_eq!(
            program.procs[0].body[1],
            Stmt::Call {
                name: "fern".into(),
                args: vec![
                    Expr::Binary {
                        op: BinOp::Mul,
                        left: Box::new(Expr::Var("size".into())),
                        right: Box::new(Expr::Number(0.5)),
                    },
                    Expr::Binary {
                        op: BinOp::Mul,
                        left: Box::new(Expr::Var("sign".into())),
                        right: Box::new(Expr::Unary {
                            op: UnaryOp::Neg,
                            expr: Box::new(Expr::Number(1.0)),
                        }),
                    },
                ],
            }
        );

        assert_eq!(
            program.procs[0].body[3],
            Stmt::Call {
                name: "fern".into(),
                args: vec![
                    Expr::Binary {
                        op: BinOp::Sub,
                        left: Box::new(Expr::Var("size".into())),
                        right: Box::new(Expr::Number(1.0)),
                    },
                    Expr::Var("sign".into()),
                ],
            }
        );

        assert_eq!(
            program.body[0],
            Stmt::Call {
                name: "fern".into(),
                args: vec![
                    Expr::Number(25.0),
                    Expr::Unary {
                        op: UnaryOp::Neg,
                        expr: Box::new(Expr::Number(1.0)),
                    },
                ],
            }
        );
    }
}
