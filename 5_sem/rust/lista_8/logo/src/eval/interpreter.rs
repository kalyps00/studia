use crate::error::{LogoError, Result};
use crate::eval::builtins::{Builtin, lookup_builtin};
use crate::eval::env::Env;
use crate::eval::value::Value;
use crate::graphics::scene::Scene;
use crate::syntax::ast::{BinOp, Expr, Program, Stmt, UnaryOp};

const MAX_CALL_DEPTH: usize = 256;

#[derive(Debug)]
pub struct EvalResult {
    pub scene: Scene,
    pub output: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flow {
    Continue,
    Stop,
}

pub fn run(program: &Program, seed: Option<u64>) -> Result<EvalResult> {
    let mut env = Env::new(seed);
    for proc in &program.procs {
        env.register_proc(proc.clone());
    }

    let mut ctx = Context {
        env,
        scene: Scene::new(),
        output: Vec::new(),
    };
    let _ = ctx.exec_block(&program.body)?;
    Ok(EvalResult {
        scene: ctx.scene,
        output: ctx.output,
    })
}

struct Context {
    env: Env,
    scene: Scene,
    output: Vec<String>,
}

fn runtime_err(message: impl Into<String>) -> LogoError {
    LogoError::Runtime {
        message: message.into(),
    }
}

fn block_of<'a>(expr: &'a Expr, cmd: &str) -> Result<&'a [Stmt]> {
    match expr {
        Expr::Block(stmts) => Ok(stmts.as_slice()),
        _ => Err(runtime_err(format!("{cmd}: expected block"))),
    }
}

impl Context {
    fn eval_num(&mut self, expr: &Expr) -> Result<f64> {
        self.eval_expr(expr)?.as_number()
    }

    fn exec_repeat(&mut self, count: usize, block: &[Stmt]) -> Result<Flow> {
        for iter_idx in 1..=count {
            self.env.set_repcount(iter_idx);
            if self.exec_block(block)? == Flow::Stop {
                return Ok(Flow::Stop);
            }
        }
        Ok(Flow::Continue)
    }

    fn exec_foreach(&mut self, items: Vec<Value>, block: &[Stmt]) -> Result<Flow> {
        for item in items {
            self.env.push_slot(item);
            let step = self.exec_block(block);
            self.env.pop_slot();
            if step? == Flow::Stop {
                return Ok(Flow::Stop);
            }
        }
        Ok(Flow::Continue)
    }

    fn exec_block(&mut self, stmts: &[Stmt]) -> Result<Flow> {
        for stmt in stmts {
            if self.exec_stmt(stmt)? == Flow::Stop {
                return Ok(Flow::Stop);
            }
        }
        Ok(Flow::Continue)
    }

    fn exec_stmt(&mut self, stmt: &Stmt) -> Result<Flow> {
        let Stmt::Call { name, args } = stmt;

        if let Some(builtin) = lookup_builtin(name) {
            return Ok(self.exec_builtin(builtin, args)?.1);
        }

        let proc = self
            .env
            .get_proc(name)
            .ok_or_else(|| runtime_err(format!("unknown proc '{name}'")))?;

        let mut values: Vec<Value> = args
            .iter()
            .map(|arg| self.eval_expr(arg))
            .collect::<Result<_>>()?;

        if values.len() > proc.params.len() {
            return Err(runtime_err(format!("too many args for '{}'", proc.name)));
        }

        for param in &proc.params[values.len()..] {
            let default_expr = param.default.as_ref().ok_or_else(|| {
                runtime_err(format!("missing arg ':{}' for '{}'", param.name, proc.name))
            })?;
            values.push(self.eval_expr(default_expr)?);
        }

        if self.env.call_depth() >= MAX_CALL_DEPTH {
            return Err(runtime_err(format!(
                "recursion limit ({MAX_CALL_DEPTH}) in '{}'",
                proc.name
            )));
        }

        self.env
            .push_frame(proc.params.into_iter().map(|p| p.name).zip(values));
        let result = self.exec_block(&proc.body);
        self.env.pop_frame();
        result.map(|_| Flow::Continue)
    }

    fn exec_builtin(&mut self, builtin: Builtin, args: &[Expr]) -> Result<(Option<Value>, Flow)> {
        let value = match builtin {
            Builtin::ClearScreen => {
                self.scene.clear();
                None
            }
            Builtin::Window => {
                self.scene.set_window_mode(true);
                None
            }
            Builtin::HideTurtle => {
                self.scene.set_visible(false);
                None
            }
            Builtin::ShowTurtle => {
                self.scene.set_visible(true);
                None
            }
            Builtin::PenUp => {
                self.scene.set_pen_down(false);
                None
            }
            Builtin::PenDown => {
                self.scene.set_pen_down(true);
                None
            }
            Builtin::Forward => {
                let d = self.eval_num(&args[0])?;
                self.scene.forward(d);
                None
            }
            Builtin::Back => {
                let d = self.eval_num(&args[0])?;
                self.scene.back(d);
                None
            }
            Builtin::Right => {
                let a = self.eval_num(&args[0])?;
                self.scene.turn_right(a);
                None
            }
            Builtin::Left => {
                let a = self.eval_num(&args[0])?;
                self.scene.turn_left(a);
                None
            }
            Builtin::SetColor => {
                let val = self.eval_expr(&args[0])?;
                let color = val.as_word()?;
                csscolorparser::parse(color)
                    .map_err(|_| runtime_err(format!("unknown color '{color}'")))?;
                self.scene.set_color(color.to_ascii_lowercase());
                None
            }
            Builtin::SetLabelHeight => {
                let h = self.eval_num(&args[0])?;
                if h <= 0.0 || !h.is_finite() {
                    return Err(runtime_err(format!("bad label height: {h}")));
                }
                self.scene.set_label_height(h);
                None
            }
            Builtin::SetTurtle => {
                let id_f = self.eval_num(&args[0])?;
                if !id_f.is_finite() || id_f.trunc() < 1.0 {
                    return Err(runtime_err(format!("bad turtle id: {id_f}")));
                }
                self.scene.set_turtle(id_f.trunc() as usize);
                None
            }
            Builtin::Label => {
                let text = self.eval_expr(&args[0])?.to_logo_string();
                self.scene.label(text);
                None
            }
            Builtin::Wait => {
                let _ = self.eval_num(&args[0])?;
                None
            }
            Builtin::Print => {
                let parts: Vec<String> = args
                    .iter()
                    .map(|arg| Ok(self.eval_expr(arg)?.to_logo_string()))
                    .collect::<Result<_>>()?;
                self.output.push(parts.join(" "));
                None
            }

            Builtin::Stop => return Ok((None, Flow::Stop)),
            Builtin::If => {
                let cond = self.eval_expr(&args[0])?.as_bool()?;
                let block = block_of(&args[1], "if")?;
                let flow = if cond {
                    self.exec_block(block)?
                } else {
                    Flow::Continue
                };
                return Ok((None, flow));
            }
            Builtin::Repeat => {
                let count_f = self.eval_num(&args[0])?;
                if count_f < 0.0 || !count_f.is_finite() {
                    return Err(runtime_err(format!("bad repeat count: {count_f}")));
                }
                let block = block_of(&args[1], "repeat")?;
                self.env.push_repcount(0);
                let result = self.exec_repeat(count_f.trunc() as usize, block);
                self.env.pop_repcount();
                return Ok((None, result?));
            }
            Builtin::ForEach => {
                let items = self.eval_expr(&args[0])?.into_items()?;
                let block = block_of(&args[1], "foreach")?;
                let flow = self.exec_foreach(items, block)?;
                return Ok((None, flow));
            }

            Builtin::Repcount => {
                let count = self
                    .env
                    .current_repcount()
                    .ok_or_else(|| runtime_err("repcount outside repeat"))?;
                Some(Value::Number(count as f64))
            }
            Builtin::Random => {
                let upper_f = self.eval_num(&args[0])?;
                let upper = upper_f.trunc() as i64;
                if upper <= 0 {
                    return Err(runtime_err(format!("bad random arg: {upper_f}")));
                }
                Some(Value::Number(self.env.random_int(upper as u64) as f64))
            }
            Builtin::Pick => {
                let list_val = self.eval_expr(&args[0])?;
                let chosen = self
                    .env
                    .pick(list_val.as_list()?)
                    .ok_or_else(|| runtime_err("pick on empty list"))?;
                Some(chosen.clone())
            }
            Builtin::EmptyP => Some(Value::Bool(self.eval_expr(&args[0])?.is_empty())),
            Builtin::First => Some(self.eval_expr(&args[0])?.first()?),
            Builtin::ButFirst => Some(self.eval_expr(&args[0])?.butfirst()?),
            Builtin::Sentence => {
                let mut result = Vec::new();
                for arg in args {
                    match self.eval_expr(arg)? {
                        Value::List(items) => result.extend(items),
                        other => result.push(other),
                    }
                }
                Some(Value::List(result))
            }
        };

        Ok((value, Flow::Continue))
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value> {
        match expr {
            Expr::Number(n) => Ok(Value::Number(*n)),
            Expr::Word(w) => Ok(Value::Word(w.clone())),
            Expr::Var(name) => self
                .env
                .get_var(name)
                .cloned()
                .ok_or_else(|| runtime_err(format!("undefined var ':{name}'"))),
            Expr::Slot => self
                .env
                .current_slot()
                .cloned()
                .ok_or_else(|| runtime_err("'?' outside foreach")),
            Expr::List(items) => Ok(Value::List(items.clone())),
            Expr::Block(_) => Err(runtime_err("unexpected block")),
            Expr::Call { name, args } => {
                let builtin = lookup_builtin(name)
                    .ok_or_else(|| runtime_err(format!("'{name}' returns no value")))?;
                let (value, _) = self.exec_builtin(builtin, args)?;
                value.ok_or_else(|| runtime_err(format!("'{name}' returns no value")))
            }
            Expr::Unary { op, expr } => {
                let val = self.eval_num(expr)?;
                match op {
                    UnaryOp::Neg => Ok(Value::Number(-val)),
                }
            }
            Expr::Binary { op, left, right } => {
                let lhs = self.eval_expr(left)?;
                let rhs = self.eval_expr(right)?;
                match op {
                    BinOp::Add => Ok(Value::Number(lhs.as_number()? + rhs.as_number()?)),
                    BinOp::Sub => Ok(Value::Number(lhs.as_number()? - rhs.as_number()?)),
                    BinOp::Mul => Ok(Value::Number(lhs.as_number()? * rhs.as_number()?)),
                    BinOp::Div => {
                        let denom = rhs.as_number()?;
                        if denom == 0.0 {
                            return Err(runtime_err("division by zero"));
                        }
                        Ok(Value::Number(lhs.as_number()? / denom))
                    }
                    BinOp::Lt => Ok(Value::Bool(lhs.as_number()? < rhs.as_number()?)),
                    BinOp::Gt => Ok(Value::Bool(lhs.as_number()? > rhs.as_number()?)),
                    BinOp::Le => Ok(Value::Bool(lhs.as_number()? <= rhs.as_number()?)),
                    BinOp::Ge => Ok(Value::Bool(lhs.as_number()? >= rhs.as_number()?)),
                    BinOp::Eq => Ok(Value::Bool(lhs.equals(&rhs))),
                    BinOp::Ne => Ok(Value::Bool(!lhs.equals(&rhs))),
                }
            }
        }
    }
}
