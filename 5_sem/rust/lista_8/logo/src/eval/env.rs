use std::collections::HashMap;

use rand::seq::IndexedRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use unicase::UniCase;

use crate::eval::value::Value;
use crate::syntax::ast::ProcDef;

#[derive(Debug)]
pub struct Env {
    procs: HashMap<UniCase<String>, ProcDef>,
    frames: Vec<HashMap<UniCase<String>, Value>>,
    repcounts: Vec<usize>,
    slots: Vec<Value>,
    rng: ChaCha8Rng,
}

impl Env {
    pub fn new(seed: Option<u64>) -> Self {
        let rng = match seed {
            Some(s) => ChaCha8Rng::seed_from_u64(s),
            None => ChaCha8Rng::from_os_rng(),
        };
        Self {
            procs: HashMap::new(),
            frames: Vec::new(),
            repcounts: Vec::new(),
            slots: Vec::new(),
            rng,
        }
    }

    pub fn register_proc(&mut self, proc: ProcDef) {
        self.procs.insert(UniCase::new(proc.name.clone()), proc);
    }

    pub fn get_proc(&self, name: &str) -> Option<ProcDef> {
        self.procs.get(&UniCase::new(name.to_string())).cloned()
    }

    pub fn push_frame(&mut self, bindings: impl IntoIterator<Item = (String, Value)>) {
        let frame = bindings
            .into_iter()
            .map(|(k, v)| (UniCase::new(k), v))
            .collect();
        self.frames.push(frame);
    }

    pub fn pop_frame(&mut self) {
        self.frames.pop();
    }

    pub fn call_depth(&self) -> usize {
        self.frames.len()
    }

    pub fn get_var(&self, name: &str) -> Option<&Value> {
        let key = UniCase::new(name.to_string());
        self.frames.iter().rev().find_map(|frame| frame.get(&key))
    }

    pub fn push_repcount(&mut self, value: usize) {
        self.repcounts.push(value);
    }

    pub fn set_repcount(&mut self, value: usize) {
        if let Some(top) = self.repcounts.last_mut() {
            *top = value;
        }
    }

    pub fn pop_repcount(&mut self) {
        self.repcounts.pop();
    }

    pub fn current_repcount(&self) -> Option<usize> {
        self.repcounts.last().copied()
    }

    pub fn push_slot(&mut self, value: Value) {
        self.slots.push(value);
    }

    pub fn pop_slot(&mut self) {
        self.slots.pop();
    }

    pub fn current_slot(&self) -> Option<&Value> {
        self.slots.last()
    }

    pub fn random_int(&mut self, upper_exclusive: u64) -> u64 {
        self.rng.random_range(0..upper_exclusive)
    }

    pub fn pick<'a>(&mut self, items: &'a [Value]) -> Option<&'a Value> {
        items.choose(&mut self.rng)
    }
}
