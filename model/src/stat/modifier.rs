use serde::{Deserialize, Serialize};

use crate::{
    effect::effect::EffectId,
    enums::modifier_type::{ModifierCategory, ModifierType},
};

// For now I think the best option is to make it according to an EffectId
pub type ModifierId = EffectId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Modifier {
    modifier: ModifierType,
    category: ModifierCategory,
    stacks: usize,
    max_stacks: Option<usize>, // If not stackable => max_stacks = 1
}

impl Modifier {
    pub fn new(modifier: ModifierType, category: ModifierCategory) -> Self {
        Self {
            modifier,
            category,
            stacks: 1,
            max_stacks: Some(1),
        }
    }

    pub fn stackable(modifier: ModifierType, category: ModifierCategory, stacks: usize) -> Self {
        Self {
            modifier,
            category,
            stacks: stacks,
            max_stacks: None,
        }
    }

    pub fn with_max_stacks(
        modifier: ModifierType,
        category: ModifierCategory,
        stacks: usize,
        max_stacks: usize,
    ) -> Self {
        Self {
            modifier,
            category,
            stacks: stacks.min(max_stacks),
            max_stacks: Some(max_stacks),
        }
    }

    pub fn is_stackable(&self) -> bool {
        !self.max_stacks.is_some_and(|x| x == 1)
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

    pub(crate) fn add_stacks(&mut self, stacks: usize) -> usize {
        let current = self.stacks;
        self.stacks = match self.max_stacks {
            Some(max) => max.min(current.saturating_add(stacks)),
            None => current.saturating_add(stacks),
        };

        self.stacks
    }

    pub(crate) fn remove_stacks(&mut self, stacks: usize) -> usize {
        let current = self.stacks;
        self.stacks = current.saturating_sub(stacks);
        self.stacks
    }
}
