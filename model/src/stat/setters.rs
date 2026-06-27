use crate::{
    enums::modifier_type::ModifierType,
    stat::{
        Stat,
        modifier::{Modifier, ModifierId},
        operation::Operation,
    },
};

impl Stat {
    fn delta_modifier(&mut self, modifier_type: &ModifierType, op: Operation) {
        match modifier_type {
            ModifierType::Additive(val) => self.sum += *val * op,
            ModifierType::Multiplicative(val) => self.product *= val.powf(f64::from(op)),
            ModifierType::Nullify if op.is_add() => self.nullified_count += op.stacks(),
            ModifierType::Nullify => {
                self.nullified_count = self.nullified_count.saturating_sub(op.stacks())
            }
        }
        self.dirty.set(true);
    }

    pub fn insert_modifier(&mut self, id: ModifierId, modifier: Modifier) {
        if let Some(old) = self.modifiers.remove(&id) {
            self.delta_modifier(
                &old.modifier(),
                Operation::Remove(old.stacks()),
            );
        }

        let op = Operation::Add(modifier.stacks());
        let modifier_type = modifier.modifier();

        self.modifiers.insert(id, modifier);
        self.delta_modifier(&modifier_type, op);
    }

    pub fn remove_modifier(&mut self, id: &ModifierId) -> Option<Modifier> {
        let modifier = self.modifiers.remove(id)?;
        self.delta_modifier(&modifier.modifier(), Operation::Remove(modifier.stacks()));
        Some(modifier)
    }

    pub fn set_base(&mut self, value: f64) {
        self.base = value;
        self.dirty.set(true);
    }

    fn delta_stacks(&mut self, id: &ModifierId, op: Operation) -> Option<usize> {
        let (modifier_type, old) = {
            let m = self.modifiers.get(id)?;
            (m.modifier(), m.stacks())
        };
        let new = self.modifiers.get_mut(id)?.delta_stacks(op);
        let diff = old.abs_diff(new);
        self.delta_modifier(
            &modifier_type,
            match op {
                Operation::Add(_) => Operation::Add(diff),
                Operation::Remove(_) => Operation::Remove(diff),
            },
        );
        Some(new)
    }

    pub fn add_stacks(&mut self, id: &ModifierId, stacks: usize) -> Option<usize> {
        self.delta_stacks(id, Operation::Add(stacks))
    }

    pub fn remove_stacks(&mut self, id: &ModifierId, stacks: usize) -> Option<usize> {
        let new = self.delta_stacks(id, Operation::Remove(stacks))?;
        if new == 0 {
            self.modifiers.remove(id);
        }
        Some(new)
    }
}
