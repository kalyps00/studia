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
                message: format!("oczekiwano liczby, otrzymano słowo '{w}'"),
            }),
            other => Err(LogoError::Runtime {
                message: format!("oczekiwano liczby, otrzymano {other:?}"),
            }),
        }
    }

    pub fn as_word(&self) -> Result<&str> {
        match self {
            Value::Word(w) => Ok(w.as_str()),
            other => Err(LogoError::Runtime {
                message: format!("oczekiwano słowa, otrzymano {other:?}"),
            }),
        }
    }

    pub fn as_list(&self) -> Result<&[Value]> {
        match self {
            Value::List(items) => Ok(items.as_slice()),
            other => Err(LogoError::Runtime {
                message: format!("oczekiwano listy, otrzymano {other:?}"),
            }),
        }
    }

    pub fn as_bool(&self) -> Result<bool> {
        match self {
            Value::Bool(b) => Ok(*b),
            Value::Word(w) if w.eq_ignore_ascii_case("true") => Ok(true),
            Value::Word(w) if w.eq_ignore_ascii_case("false") => Ok(false),
            other => Err(LogoError::Runtime {
                message: format!("oczekiwano wartości logicznej, otrzymano {other:?}"),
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

    pub fn to_logo_string(&self) -> String {
        match self {
            Value::Number(n) if n.fract() == 0.0 && n.is_finite() => format!("{}", *n as i64),
            Value::Number(n) => format!("{n}"),
            Value::Word(w) => w.clone(),
            Value::Bool(b) => if *b { "true" } else { "false" }.into(),
            Value::List(items) => items
                .iter()
                .map(Value::to_logo_string)
                .collect::<Vec<_>>()
                .join(" "),
        }
    }
}
