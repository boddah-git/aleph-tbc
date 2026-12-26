use crate::model::{Stat, modifier::ModifierType, operation::Operation};

impl Stat {
    pub fn apply_operation(&mut self, modifier_type: ModifierType, op: Operation) {
        match modifier_type {
            ModifierType::Additive(val) => self.sum += val * op,
            // A x0 multiplier can't be undone by division, so it is counted like a nullify.
            ModifierType::Multiplicative(0.0) | ModifierType::Nullify => {
                self.nullified_count = if op.is_add() {
                    self.nullified_count.saturating_add(op.stacks())
                } else {
                    self.nullified_count.saturating_sub(op.stacks())
                };
            }
            ModifierType::Multiplicative(val) => self.product *= val.powf(f64::from(op)),
        }
        self.dirty.set(true);
    }

    pub fn set_base(&mut self, value: f64) {
        self.base = value;
        self.dirty.set(true);
    }
}
