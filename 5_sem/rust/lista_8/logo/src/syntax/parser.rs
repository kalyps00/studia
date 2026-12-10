use std::collections::HashMap;
use unicase::UniCase;

use crate::error::{LogoError, Result, Span};
use crate::eval::builtins::{Builtin, builtin_arities, lookup_builtin};
use crate::eval::value::Value;
use crate::syntax::ast::{Arity, BinOp, Expr, Param, ProcDef, Program, Stmt, UnaryOp};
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

fn is_opt_param_at(tokens: &[Spanned<Token>], idx: usize) -> bool {
    matches!(
        (tokens.get(idx), tokens.get(idx + 1)),
        (
            Some(Spanned {
                node: Token::LBracket,
                ..
            }),
            Some(Spanned {
                node: Token::Var(_),
                ..
            })
        )
    )
}

fn skip_balanced_brackets(tokens: &[Spanned<Token>], start: usize) -> Result<usize> {
    let mut depth = 1usize;
    let mut j = start + 1;
    while j < tokens.len() && depth > 0 {
        match tokens[j].node {
            Token::LBracket => depth += 1,
            Token::RBracket => depth -= 1,
            _ => {}
        }
        j += 1;
    }
    if depth != 0 {
        return Err(LogoError::ParseEof {
            message: "unclosed '['".into(),
        });
    }
    Ok(j)
}

fn collect_arities(tokens: &[Spanned<Token>]) -> Result<HashMap<UniCase<String>, Arity>> {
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
            message: "expected proc name".into(),
        })?;
        let Token::Word(name) = &name_tok.node else {
            return Err(LogoError::Parse {
                span: name_tok.span.clone(),
                message: "proc name must be a word".into(),
            });
        };

        let mut j = i + 2;
        let mut required = 0;
        while matches!(
            tokens.get(j),
            Some(Spanned {
                node: Token::Var(_),
                ..
            })
        ) {
            required += 1;
            j += 1;
        }

        let mut optional = 0;
        while is_opt_param_at(tokens, j) {
            j = skip_balanced_brackets(tokens, j)?;
            optional += 1;
        }

        arities.insert(
            UniCase::new(name.clone()),
            Arity::new(required, required, Some(required + optional)),
        );
        i = j;
    }

    Ok(arities)
}

struct Parser<'a> {
    tokens: &'a [Spanned<Token>],
    pos: usize,
    arities: HashMap<UniCase<String>, Arity>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Spanned<Token>> {
        self.tokens.get(self.pos)
    }

    fn peek_at(&self, offset: usize) -> Option<&'a Spanned<Token>> {
        self.tokens.get(self.pos + offset)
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
                message: format!("{msg}, got {:?}", tok.node),
            });
        }
        Ok(())
    }

    fn expect_word(&mut self, message: &str) -> Result<(String, Span)> {
        let tok = self.next_or_eof(message)?;
        let Token::Word(name) = &tok.node else {
            return Err(LogoError::Parse {
                span: tok.span.clone(),
                message: format!("{message}, got {:?}", tok.node),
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
        let (name, _) = self.expect_word("expected proc name")?;

        let mut params = Vec::new();
        while let Some(Spanned {
            node: Token::Var(param),
            ..
        }) = self.peek()
        {
            params.push(Param {
                name: param.clone(),
                default: None,
            });
            self.next();
        }

        while is_opt_param_at(self.tokens, self.pos) {
            self.next();
            let Some(Spanned {
                node: Token::Var(param_name),
                ..
            }) = self.next()
            else {
                unreachable!()
            };
            let default = self.parse_expr()?;
            self.expect_token(&Token::RBracket, "expected ']'")?;
            params.push(Param {
                name: param_name.clone(),
                default: Some(default),
            });
        }

        let mut body = Vec::new();
        while !self.is_word("end") {
            if self.peek().is_none() {
                return Err(LogoError::ParseEof {
                    message: format!("missing 'end' for '{name}'"),
                });
            }
            body.push(self.parse_stmt()?);
        }
        self.next();

        Ok(ProcDef { name, params, body })
    }

    fn parse_stmt(&mut self) -> Result<Stmt> {
        let tok = self.next_or_eof("expected command")?;
        let (name, args) = match &tok.node {
            Token::Word(name) => (name.clone(), self.parse_call_args(name, &tok.span)?),
            Token::LParen => self.parse_paren_call()?,
            other => {
                return Err(LogoError::Parse {
                    span: tok.span.clone(),
                    message: format!("expected command, got {other:?}"),
                });
            }
        };
        Ok(Stmt::Call { name, args })
    }

    fn parse_paren_call(&mut self) -> Result<(String, Vec<Expr>)> {
        let (name, span) = self.expect_word("expected command after '('")?;
        let args = self.parse_paren_call_args(&name, &span)?;
        Ok((name, args))
    }

    fn lookup_arity(&self, name: &str, span: &Span) -> Result<Arity> {
        self.arities
            .get(&UniCase::new(name.to_string()))
            .copied()
            .ok_or_else(|| LogoError::Parse {
                span: span.clone(),
                message: format!("unknown command '{name}'"),
            })
    }

    fn takes_block_at_1(name: &str) -> bool {
        matches!(
            lookup_builtin(name),
            Some(Builtin::Repeat | Builtin::If | Builtin::ForEach)
        )
    }

    fn parse_arg(&mut self, takes_block: bool, idx: usize) -> Result<Expr> {
        if takes_block && idx == 1 {
            self.parse_block()
        } else {
            self.parse_expr()
        }
    }

    fn parse_call_args(&mut self, name: &str, span: &Span) -> Result<Vec<Expr>> {
        let arity = self.lookup_arity(name, span)?;
        let takes_block = Self::takes_block_at_1(name);
        (0..arity.default)
            .map(|idx| self.parse_arg(takes_block, idx))
            .collect()
    }

    fn parse_paren_call_args(&mut self, name: &str, span: &Span) -> Result<Vec<Expr>> {
        let arity = self.lookup_arity(name, span)?;
        let takes_block = Self::takes_block_at_1(name);

        let mut args = Vec::new();
        while !self.at_token(&Token::RParen) {
            if self.peek().is_none() {
                return Err(LogoError::ParseEof {
                    message: "unclosed '('".into(),
                });
            }
            args.push(self.parse_arg(takes_block, args.len())?);
        }
        self.next();

        if !arity.accepts(args.len()) {
            return Err(LogoError::Parse {
                span: span.clone(),
                message: format!("wrong arg count for '{name}': got {}", args.len()),
            });
        }
        Ok(args)
    }

    fn parse_block(&mut self) -> Result<Expr> {
        self.expect_token(&Token::LBracket, "expected '['")?;
        let mut stmts = Vec::new();
        while !self.at_token(&Token::RBracket) {
            if self.peek().is_none() {
                return Err(LogoError::ParseEof {
                    message: "unclosed '['".into(),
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
            let tok = self.next_or_eof("unclosed '['")?;
            let item = match &tok.node {
                Token::Number(n) => Value::Number(*n),
                Token::Word(w) => Value::Word(w.clone()),
                Token::QuotedWord(w) => Value::Word(format!("\"{w}")),
                Token::Var(v) => Value::Word(format!(":{v}")),
                Token::LBracket => Value::List(self.parse_list()?),
                other => {
                    return Err(LogoError::Parse {
                        span: tok.span.clone(),
                        message: format!("unexpected token in list: {other:?}"),
                    });
                }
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
        let tok = self.next_or_eof("expected expr")?;

        match &tok.node {
            Token::Number(n) => Ok(Expr::Number(*n)),
            Token::QuotedWord(w) => Ok(Expr::Word(w.clone())),
            Token::Var(v) => Ok(Expr::Var(v.clone())),
            Token::Question => Ok(Expr::Slot),
            Token::LBracket => Ok(Expr::List(self.parse_list()?)),
            Token::LParen => {
                let is_lisp_call = matches!(
                    self.peek(),
                    Some(Spanned { node: Token::Word(name), .. })
                        if self.arities.contains_key(&UniCase::new(name.clone()))
                ) && !self.peek_at(1).is_some_and(|t| t.node.is_infix());

                if is_lisp_call {
                    let (name, args) = self.parse_paren_call()?;
                    Ok(Expr::Call { name, args })
                } else {
                    let expr = self.parse_expr()?;
                    self.expect_token(&Token::RParen, "expected ')'")?;
                    Ok(expr)
                }
            }
            Token::Word(name) => {
                let args = self.parse_call_args(name, &tok.span)?;
                Ok(Expr::Call {
                    name: name.clone(),
                    args,
                })
            }
            other => Err(LogoError::Parse {
                span: tok.span.clone(),
                message: format!("unexpected token: {other:?}"),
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
        let tokens = tokenize(src).unwrap();
        let program = parse(&tokens).unwrap();

        assert_eq!(program.procs.len(), 1);
        assert_eq!(
            program.procs[0].params,
            vec![
                Param {
                    name: "size".into(),
                    default: None,
                },
                Param {
                    name: "sign".into(),
                    default: None,
                },
            ]
        );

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
