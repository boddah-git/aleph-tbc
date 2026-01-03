use serde::{Deserialize, Serialize};

use crate::enums::modifier_type::{ModifierCategory, ModifierType};

pub type ModifierId = u64;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Modifier {
    modifier: ModifierType,
    category: ModifierCategory,
    stacks: Option<usize>,
    max_stacks: Option<usize>,
}

impl Modifier {
    pub fn new(modifier: ModifierType, category: ModifierCategory) -> Self {
        Self {
            modifier,
            category,
            stacks: None,
            max_stacks: None,
        }
    }

    pub fn stackable(modifier: ModifierType, category: ModifierCategory, stacks: usize) -> Self {
        Self {
            modifier,
            category,
            stacks: Some(stacks),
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
            stacks: Some(stacks.min(max_stacks)),
            max_stacks: Some(max_stacks),
        }
    }

    pub fn is_stackable(&self) -> bool {
        self.stacks.is_some()
    }

    pub fn current_stacks(&self) -> usize {
        self.stacks.unwrap_or(1)
    }

    pub fn max_stack_limit(&self) -> Option<usize> {
        self.max_stacks
    }

    pub(crate) fn add_stacks(&mut self, stacks: usize) -> Option<usize> {
        if let Some(current) = self.stacks {
            self.stacks = match self.max_stacks {
                Some(max) => Some(max.min(current.saturating_add(stacks))),
                None => Some(current.saturating_add(stacks)),
            }
        }

        None
    }

    pub(crate) fn remove_stacks(&mut self, stacks: usize) -> Option<usize> {
        let current = self.stacks?;
        self.stacks = Some(current.saturating_sub(stacks));
        self.stacks
    }
}
