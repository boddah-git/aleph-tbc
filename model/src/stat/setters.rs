use crate::{
    enums::modifier_type::ModifierType,
    stat::{
        Stat,
        modifier::{Modifier, ModifierId},
    },
};

impl Stat {
    fn apply_modifier(&mut self, id: &ModifierId, stacks: usize) {
        if let Some(modifier) = self.modifiers.get(id) {
            match modifier.modifier_type() {
                ModifierType::Additive(val) => self.sum += val * (stacks as f64),
                ModifierType::Multiplicative(val) => self.product *= val.powf(stacks as f64),
                ModifierType::Nullify => self.nullified_count += stacks,
            };
            self.dirty.set(true);
        }
    }

    fn unapply_modifier(&mut self, id: &ModifierId, stacks: usize) {
        if let Some(modifier) = self.modifiers.get(id) {
            match modifier.modifier_type() {
                ModifierType::Additive(val) => self.sum -= val * (stacks as f64),
                ModifierType::Multiplicative(val) => self.product /= val.powf(stacks as f64),
                ModifierType::Nullify => {
                    self.nullified_count = self.nullified_count.saturating_sub(stacks)
                }
            };
            self.dirty.set(true);
        }
    }

    pub fn insert_modifier(&mut self, id: ModifierId, modifier: Modifier) {
        let stacks = modifier.current_stacks();

        self.modifiers.insert(id.clone(), modifier);
        self.apply_modifier(&id, stacks);
    }

    pub fn remove_modifier(&mut self, id: &ModifierId) -> Option<Modifier> {
        if let Some(modifier) = self.modifiers.remove(id) {
            let stacks = modifier.current_stacks();

            // Creating a temporary reference to avoid borrow issues
            match modifier.modifier_type() {
                ModifierType::Additive(val) => self.sum -= val * (stacks as f64),
                ModifierType::Multiplicative(val) => self.product /= val.powf(stacks as f64),
                ModifierType::Nullify => {
                    self.nullified_count = self.nullified_count.saturating_sub(stacks)
                }
            };
            self.dirty.set(true);
            Some(modifier)
        } else {
            None
        }
    }

    pub fn set_base(&mut self, value: f64) {
        self.base = value;
        self.dirty.set(true);
    }

    pub fn add_stacks(&mut self, modifier_id: &ModifierId, stacks: usize) -> Option<usize> {
        if let Some(modifier) = self.modifiers.get_mut(modifier_id) {
            let old = modifier.current_stacks();
            let new = modifier.add_stacks(stacks);
            self.apply_modifier(modifier_id, new - old);
            Some(new)
        } else {
            None
        }
    }

    pub fn remove_stacks(&mut self, modifier_id: &ModifierId, stacks: usize) -> Option<usize> {
        if let Some(modifier) = self.modifiers.get_mut(modifier_id) {
            let old = modifier.current_stacks();
            let new = modifier.remove_stacks(stacks);
            self.unapply_modifier(modifier_id, old - new);
            Some(new)
        } else {
            None
        }
    }
}
