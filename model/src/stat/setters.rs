use crate::stat::{
        Stat, modifier::ModifierType, operation::Operation,
    };

impl Stat {
    pub fn apply_operation(&mut self, modifier_type: ModifierType, op: Operation) {
        match modifier_type {
            ModifierType::Additive(val) => self.sum += val * op,
            ModifierType::Multiplicative(val) => self.product *= val.powf(f64::from(op)),
            ModifierType::Nullify if op.is_add() => self.nullified_count += op.stacks(),
            ModifierType::Nullify => {
                self.nullified_count = self.nullified_count.saturating_sub(op.stacks())
            }
        }
        self.dirty.set(true);
    }

    pub fn set_base(&mut self, value: f64) {
        self.base = value;
        self.dirty.set(true);
    }
}
