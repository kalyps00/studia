use std::collections::HashMap;
use std::sync::LazyLock;
use unicase::UniCase;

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
    If,
    Stop,
    Random,
    Pick,
    SetColor,
    SetLabelHeight,
    SetTurtle,
    Label,
    Wait,
}

const BUILTIN_SPECS: &[(&str, Builtin, usize)] = &[
    ("clearscreen", Builtin::ClearScreen, 0),
    ("cs", Builtin::ClearScreen, 0),
    ("window", Builtin::Window, 0),
    ("hideturtle", Builtin::HideTurtle, 0),
    ("ht", Builtin::HideTurtle, 0),
    ("showturtle", Builtin::ShowTurtle, 0),
    ("st", Builtin::ShowTurtle, 0),
    ("penup", Builtin::PenUp, 0),
    ("pu", Builtin::PenUp, 0),
    ("pendown", Builtin::PenDown, 0),
    ("pd", Builtin::PenDown, 0),
    ("fd", Builtin::Forward, 1),
    ("forward", Builtin::Forward, 1),
    ("bk", Builtin::Back, 1),
    ("back", Builtin::Back, 1),
    ("rt", Builtin::Right, 1),
    ("right", Builtin::Right, 1),
    ("lt", Builtin::Left, 1),
    ("left", Builtin::Left, 1),
    ("repeat", Builtin::Repeat, 2),
    ("repcount", Builtin::Repcount, 0),
    ("if", Builtin::If, 2),
    ("stop", Builtin::Stop, 0),
    ("random", Builtin::Random, 1),
    ("pick", Builtin::Pick, 1),
    ("setcolor", Builtin::SetColor, 1),
    ("setpencolor", Builtin::SetColor, 1),
    ("setpc", Builtin::SetColor, 1),
    ("setlabelheight", Builtin::SetLabelHeight, 1),
    ("setturtle", Builtin::SetTurtle, 1),
    ("label", Builtin::Label, 1),
    ("wait", Builtin::Wait, 1),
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

pub fn builtin_arities() -> HashMap<UniCase<String>, usize> {
    BUILTIN_SPECS
        .iter()
        .map(|(alias, _, arity)| (UniCase::new((*alias).to_string()), *arity))
        .collect()
}
