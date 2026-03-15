use std::collections::HashMap;

use crate::stat::{
    Stat,
    modifier::{Modifier, ModifierId},
};

impl Stat {
    // ---------------------- Basic Getters ----------------------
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

    /// Undirties the cached value and returns the result of this [`Stat`].
    fn calculate(&self) -> f64 {
        self.dirty.set(false);
        if self.is_nullified() {
            self.cached_value.set(self.clamp(0.0));
            0.0
        } else {
            let value = (self.base + self.sum) * self.product;
            let bounded_value = self.clamp(value);
            self.cached_value.set(bounded_value);
            bounded_value
        }
    }

    /// Clamps using the min and max value
    fn clamp(&self, value: f64) -> f64 {
        value.clamp(
            self.min_value.unwrap_or(f64::NEG_INFINITY),
            self.max_value.unwrap_or(f64::INFINITY),
        )
    }

    pub fn value(&self) -> f64 {
        if self.dirty.get() == true {
            self.calculate();
        }

        self.cached_value.get()
    }
}
