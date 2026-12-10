use crate::error::{LogoError, Result};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    Word(String),
    List(Vec<Value>),
    Bool(bool),
}

impl Value {
    pub fn as_number(&self) -> Result<f64> {
        match self {
            Value::Number(n) => Ok(*n),
            Value::Word(w) => w.parse::<f64>().map_err(|_| LogoError::Runtime {
                message: format!("expected number, got '{w}'"),
            }),
            other => Err(LogoError::Runtime {
                message: format!("expected number, got {other:?}"),
            }),
        }
    }

    pub fn as_word(&self) -> Result<&str> {
        match self {
            Value::Word(w) => Ok(w.as_str()),
            other => Err(LogoError::Runtime {
                message: format!("expected word, got {other:?}"),
            }),
        }
    }

    pub fn as_list(&self) -> Result<&[Value]> {
        match self {
            Value::List(items) => Ok(items.as_slice()),
            other => Err(LogoError::Runtime {
                message: format!("expected list, got {other:?}"),
            }),
        }
    }

    pub fn as_bool(&self) -> Result<bool> {
        match self {
            Value::Bool(b) => Ok(*b),
            Value::Word(w) if w.eq_ignore_ascii_case("true") => Ok(true),
            Value::Word(w) if w.eq_ignore_ascii_case("false") => Ok(false),
            other => Err(LogoError::Runtime {
                message: format!("expected bool, got {other:?}"),
            }),
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            Value::List(items) => items.is_empty(),
            Value::Word(w) => w.is_empty(),
            _ => false,
        }
    }

    pub fn first(self) -> Result<Value> {
        match self {
            Value::List(items) => items.into_iter().next().ok_or_else(|| LogoError::Runtime {
                message: "first on empty list".into(),
            }),
            Value::Word(_) | Value::Number(_) => {
                let ch =
                    self.to_logo_string()
                        .chars()
                        .next()
                        .ok_or_else(|| LogoError::Runtime {
                            message: "first on empty word".into(),
                        })?;
                Ok(Value::Word(ch.to_string()))
            }
            other => Err(LogoError::Runtime {
                message: format!("expected list or word, got {other:?}"),
            }),
        }
    }

    pub fn butfirst(self) -> Result<Value> {
        match self {
            Value::List(items) if !items.is_empty() => {
                Ok(Value::List(items.into_iter().skip(1).collect()))
            }
            Value::List(_) => Err(LogoError::Runtime {
                message: "butfirst on empty list".into(),
            }),
            Value::Word(_) | Value::Number(_) => {
                let s = self.to_logo_string();
                let mut chars = s.chars();
                if chars.next().is_none() {
                    return Err(LogoError::Runtime {
                        message: "butfirst on empty word".into(),
                    });
                }
                Ok(Value::Word(chars.collect()))
            }
            other => Err(LogoError::Runtime {
                message: format!("expected list or word, got {other:?}"),
            }),
        }
    }

    pub fn into_items(self) -> Result<Vec<Value>> {
        match self {
            Value::List(items) => Ok(items),
            Value::Word(w) => Ok(w.chars().map(|c| Value::Word(c.to_string())).collect()),
            other => Err(LogoError::Runtime {
                message: format!("expected list or word, got {other:?}"),
            }),
        }
    }

    pub fn equals(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::Word(a), Value::Word(b)) => a.eq_ignore_ascii_case(b),
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::List(a), Value::List(b)) => {
                a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.equals(y))
            }
            _ => false,
        }
    }

    pub fn to_repr_string(&self) -> String {
        match self {
            Value::Number(n) if n.fract() == 0.0 && n.is_finite() => format!("{}", *n as i64),
            Value::Number(n) => format!("{n}"),
            Value::Word(w) => w.clone(),
            Value::Bool(b) => if *b { "true" } else { "false" }.into(),
            Value::List(items) => format!(
                "[{}]",
                items
                    .iter()
                    .map(Value::to_repr_string)
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
        }
    }

    pub fn to_logo_string(&self) -> String {
        match self {
            Value::List(items) => items
                .iter()
                .map(Value::to_repr_string)
                .collect::<Vec<_>>()
                .join(" "),
            other => other.to_repr_string(),
        }
    }
}
