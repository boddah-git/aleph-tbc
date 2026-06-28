use crate::stat::{Stat, modifier::{Modifier, ModifierId}};

impl Stat {
    pub fn is_nullified(&self) -> bool {
        self.nullified_count > 0
    }

    pub(crate) fn clamp(&self, value: f64) -> f64 {
        value.clamp(
            self.min_value.unwrap_or(f64::NEG_INFINITY),
            self.max_value.unwrap_or(f64::INFINITY),
        )
    }

    pub fn get_modifier(&self, id: ModifierId) -> Option<&Modifier> {
        self.modifiers.get(&id)
    }

    pub fn value(&self) -> f64 {
        if !self.dirty.get() {
            return self.cached_value.get();
        }

        let raw = (!self.is_nullified())
            .then(|| (self.base + self.sum) * self.product)
            .unwrap_or(0.0);

        self.cached_value.set(self.clamp(raw));
        self.dirty.set(false);

        self.cached_value.get()
    }
}
