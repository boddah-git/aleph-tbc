use std::collections::HashMap;

use num_traits::Zero;

use crate::stat::{
    Stat,
    modifier::{Modifier, ModifierId},
};

impl Stat {
    pub fn mark_dirty(&mut self) {
        self.dirty.set(true);
    }

    pub fn get_modifiers_mut(&mut self) -> &mut HashMap<ModifierId, Modifier> {
        &mut self.modifiers
    }

    pub fn add_sum(&mut self, value: f64) {
        self.sum += value;
        self.mark_dirty();
    }

    pub fn remove_sum(&mut self, value: f64) {
        self.sum -= value;
        self.mark_dirty();
    }

    pub fn mul_product(&mut self, value: f64) {
        self.product *= value;
        self.mark_dirty();
    }

    pub fn div_product(&mut self, value: f64) {
        if !value.is_zero() {
            self.product /= value;
            self.mark_dirty();
        }
    }

    pub fn increment_nullify(&mut self) -> usize {
        self.nullify_count = self.nullify_count.saturating_add(1);
        self.mark_dirty();
        self.nullify_count
    }

    pub fn decrement_nullify(&mut self) -> usize {
        self.nullify_count = self.nullify_count.saturating_sub(1);
        self.mark_dirty();
        self.nullify_count
    }

    pub fn set_base(&mut self, value: f64) {
        self.base = value
    }

    pub fn add_stacks(&mut self, modifier_id: ModifierId, stacks: usize) {
        if let Some(modifier) = self.modifiers.get_mut(&modifier_id) {
            modifier.add_stacks(stacks);
        };
    }

    pub fn remove_stacks(&mut self, modifier_id: ModifierId, stacks: usize) {
        if let Some(modifier) = self.modifiers.get_mut(&modifier_id) {
            modifier.remove_stacks(stacks);
        }
    }
}
