use crate::{
    effect::EffectId, stat::operation::Operation,
};
use getset::{CopyGetters, Getters};
use serde::{Deserialize, Serialize};

pub type ModifierId = EffectId;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ModifierType {
    Additive(f64),
    Multiplicative(f64),
    Nullify,
}

#[derive(Debug, Clone, Serialize, Deserialize, Getters, CopyGetters, Copy)]
#[get_copy = "pub"]
pub struct Modifier {
    modifier: ModifierType,
    stacks: usize,
    max_stacks: Option<usize>,
}

pub struct ModifierBuilder {
    modifier: ModifierType,
    stacks: usize,
    max_stacks: Option<usize>,
}

impl ModifierBuilder {
    fn new(modifier: ModifierType) -> Self {
        Self {
            modifier,
            stacks: 1,
            max_stacks: None,
        }
    }

    /// Makes the modifier stackable. Call `.max_stacks()` after to add a ceiling.
    pub fn stacks(mut self, stacks: usize) -> Self {
        self.stacks = stacks;
        self.max_stacks = None;
        self
    }

    pub fn max_stacks(mut self, max: usize) -> Self {
        self.max_stacks = Some(max);
        self.stacks = self.stacks.min(max);
        self
    }

    pub fn build(self) -> Modifier {
        Modifier {
            modifier: self.modifier,
            stacks: self.stacks,
            max_stacks: self.max_stacks,
        }
    }
}

impl Modifier {
    pub fn builder(modifier: ModifierType) -> ModifierBuilder {
        ModifierBuilder::new(modifier)
    }

    pub fn is_stackable(&self) -> bool {
        self.max_stacks.map_or(true, |max| max > 1)
    }

    pub(crate) fn delta_stacks(&mut self, op: Operation) -> usize {
        self.stacks = match op {
            Operation::Add(s) => match self.max_stacks {
                Some(max) => max.min(self.stacks.saturating_add(s)),
                None => self.stacks.saturating_add(s),
            },
            Operation::Remove(s) => self.stacks.saturating_sub(s),
        };
        self.stacks
    }
}
