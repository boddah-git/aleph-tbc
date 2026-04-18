use crate::{
    effect::effect::EffectId, enums::modifier_type::ModifierType, stat::operation::Operation,
};
use serde::{Deserialize, Serialize};

pub type ModifierId = EffectId;

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    pub fn new(modifier: ModifierType) -> Self {
        Self {
            modifier,
            stacks: 1,
            max_stacks: Some(1),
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

    pub fn current_stacks(&self) -> usize {
        self.stacks
    }
    pub fn max_stack_limit(&self) -> Option<usize> {
        self.max_stacks
    }
    pub fn modifier_type(&self) -> ModifierType {
        self.modifier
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
