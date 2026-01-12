use std::collections::HashMap;

use crate::stat::{
    Stat,
    modifier::{Modifier, ModifierId},
};

impl Stat {
    pub fn base(&self) -> f64 {
        self.base
    }

    pub fn is_nullified(&self) -> bool {
        self.nullify_count > 0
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

    pub fn calculate(&self) -> f64 {
        if self.is_nullified() {
            self.cached_value.set(self.apply_bounds(0.0));
        }

        self.dirty.set(false);
        let value = (self.base + self.sum) * self.product;
        let bounded_value = self.apply_bounds(value);
        self.cached_value.set(bounded_value);

        bounded_value
    }

    pub fn apply_bounds(&self, value: f64) -> f64 {
        let mut out = value;

        if let Some(min) = self.min_value {
            out = out.max(min);
        }

        if let Some(max) = self.max_value {
            out = out.min(max);
        }

        out
    }

    pub fn value(&self) -> f64 {
        if self.dirty.get() == true {
            self.calculate();
        }

        self.cached_value.get()
    }
}
