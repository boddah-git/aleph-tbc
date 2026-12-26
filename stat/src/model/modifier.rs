use aleph_core::ids::EffectId;

use getset::{CopyGetters, Getters};

pub type ModifierId = EffectId;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModifierType {
    Additive(f64),
    Multiplicative(f64),
    Nullify,
}

#[derive(Debug, Clone, Getters, CopyGetters, Copy)]
#[get_copy = "pub"]
pub struct ModifierDefinition {
    modifier: ModifierType,
    max_stacks: Option<usize>,
}

pub struct ModifierBuilder {
    modifier: ModifierType,
    max_stacks: Option<usize>,
}

impl ModifierBuilder {
    fn new(modifier: ModifierType) -> Self {
        Self {
            modifier,
            max_stacks: None,
        }
    }

    pub fn not_stackable(mut self) -> Self {
        self.max_stacks = Some(1);
        self
    }

    pub fn max_stacks(mut self, max: usize) -> Self {
        self.max_stacks = Some(max);
        self
    }

    pub fn build(self) -> ModifierDefinition {
        ModifierDefinition {
            modifier: self.modifier,
            max_stacks: self.max_stacks,
        }
    }
}

impl ModifierDefinition {
    pub fn builder(modifier: ModifierType) -> ModifierBuilder {
        ModifierBuilder::new(modifier)
    }

    pub fn is_stackable(&self) -> bool {
        self.max_stacks.is_none_or(|max| max > 1)
    }
}
