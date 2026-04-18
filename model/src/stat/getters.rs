use crate::stat::{
    Stat,
    modifier::{Modifier, ModifierId},
};
use std::collections::HashMap;

impl Stat {
    pub fn base(&self) -> f64 {
        self.base
    }
    pub fn is_nullified(&self) -> bool {
        self.nullified_count > 0
    }
    pub fn min_value(&self) -> Option<f64> {
        self.min_value
    }
    pub fn max_value(&self) -> Option<f64> {
        self.max_value
    }
    pub fn modifiers(&self) -> &HashMap<ModifierId, Modifier> {
        &self.modifiers
    }

    pub(crate) fn clamp(&self, value: f64) -> f64 {
        value.clamp(
            self.min_value.unwrap_or(f64::NEG_INFINITY),
            self.max_value.unwrap_or(f64::INFINITY),
        )
    }

    pub fn value(&self) -> f64 {
        if self.dirty.get() {
            let raw = if self.is_nullified() {
                0.0
            } else {
                (self.base + self.sum) * self.product
            };
            self.cached_value.set(self.clamp(raw));
            self.dirty.set(false);
        }
        self.cached_value.get()
    }
}
