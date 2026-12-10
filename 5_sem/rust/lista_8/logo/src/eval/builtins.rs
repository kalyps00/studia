use std::collections::HashMap;
use std::sync::LazyLock;
use unicase::UniCase;

use crate::syntax::ast::Arity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    ClearScreen,
    Window,
    HideTurtle,
    ShowTurtle,
    PenUp,
    PenDown,
    Forward,
    Back,
    Right,
    Left,
    Repeat,
    Repcount,
    ForEach,
    If,
    Stop,
    Random,
    Pick,
    EmptyP,
    First,
    ButFirst,
    Sentence,
    Print,
    SetColor,
    SetLabelHeight,
    SetTurtle,
    Label,
    Wait,
}

const BUILTIN_SPECS: &[(&str, Builtin, Arity)] = &[
    ("clearscreen", Builtin::ClearScreen, Arity::fixed(0)),
    ("window", Builtin::Window, Arity::fixed(0)),
    ("hideturtle", Builtin::HideTurtle, Arity::fixed(0)),
    ("showturtle", Builtin::ShowTurtle, Arity::fixed(0)),
    ("penup", Builtin::PenUp, Arity::fixed(0)),
    ("pu", Builtin::PenUp, Arity::fixed(0)),
    ("pendown", Builtin::PenDown, Arity::fixed(0)),
    ("pd", Builtin::PenDown, Arity::fixed(0)),
    ("fd", Builtin::Forward, Arity::fixed(1)),
    ("forward", Builtin::Forward, Arity::fixed(1)),
    ("bk", Builtin::Back, Arity::fixed(1)),
    ("back", Builtin::Back, Arity::fixed(1)),
    ("rt", Builtin::Right, Arity::fixed(1)),
    ("right", Builtin::Right, Arity::fixed(1)),
    ("lt", Builtin::Left, Arity::fixed(1)),
    ("left", Builtin::Left, Arity::fixed(1)),
    ("repeat", Builtin::Repeat, Arity::fixed(2)),
    ("repcount", Builtin::Repcount, Arity::fixed(0)),
    ("foreach", Builtin::ForEach, Arity::fixed(2)),
    ("if", Builtin::If, Arity::fixed(2)),
    ("stop", Builtin::Stop, Arity::fixed(0)),
    ("random", Builtin::Random, Arity::fixed(1)),
    ("pick", Builtin::Pick, Arity::fixed(1)),
    ("emptyp", Builtin::EmptyP, Arity::fixed(1)),
    ("first", Builtin::First, Arity::fixed(1)),
    ("butfirst", Builtin::ButFirst, Arity::fixed(1)),
    ("sentence", Builtin::Sentence, Arity::new(0, 2, None)),
    ("print", Builtin::Print, Arity::new(0, 1, None)),
    ("setcolor", Builtin::SetColor, Arity::fixed(1)),
    ("setlabelheight", Builtin::SetLabelHeight, Arity::fixed(1)),
    ("setturtle", Builtin::SetTurtle, Arity::fixed(1)),
    ("label", Builtin::Label, Arity::fixed(1)),
    ("wait", Builtin::Wait, Arity::fixed(1)),
];

static BUILTIN_MAP: LazyLock<HashMap<UniCase<&'static str>, Builtin>> = LazyLock::new(|| {
    BUILTIN_SPECS
        .iter()
        .map(|&(alias, builtin, _)| (UniCase::new(alias), builtin))
        .collect()
});

pub fn lookup_builtin(name: &str) -> Option<Builtin> {
    BUILTIN_MAP.get(&UniCase::new(name)).copied()
}

pub fn builtin_arities() -> HashMap<UniCase<String>, Arity> {
    BUILTIN_SPECS
        .iter()
        .map(|(alias, _, arity)| (UniCase::new((*alias).to_string()), *arity))
        .collect()
}
