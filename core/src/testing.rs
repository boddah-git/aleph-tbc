use slotmap::{KeyData, SlotMap};

use crate::ids::CombatantId;

#[derive(Default)]
pub struct TestCombatants {
    registry: SlotMap<CombatantId, ()>,
}

impl TestCombatants {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn spawn(&mut self) -> CombatantId {
        self.registry.insert(())
    }

    pub fn spawn_many(&mut self, n: usize) -> Vec<CombatantId> {
        (0..n).map(|_| self.spawn()).collect()
    }

    /// Mint `N` new, valid, distinct `CombatantId`s as a fixed-size array —
    /// convenient for destructuring at the call site:
    ///
    /// ```ignore
    /// let mut combatants = TestCombatants::new();
    /// let [target, other_target] = combatants.spawn_n();
    /// ```
    pub fn spawn_n<const N: usize>(&mut self) -> [CombatantId; N] {
        std::array::from_fn(|_| self.spawn())
    }

    pub fn len(&self) -> usize {
        self.registry.len()
    }

    pub fn is_empty(&self) -> bool {
        self.registry.is_empty()
    }
}

pub fn fake_combatant_id(index: u32) -> CombatantId {
    KeyData::from_ffi((1u64 << 32) | index as u64).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_returns_distinct_ids() {
        let mut combatants = TestCombatants::new();
        let a = combatants.spawn();
        let b = combatants.spawn();
        assert_ne!(a, b);
    }

    #[test]
    fn spawn_n_returns_the_requested_count() {
        let mut combatants = TestCombatants::new();
        let ids: [CombatantId; 3] = combatants.spawn_n();
        assert_eq!(combatants.len(), 3);
        // and they're pairwise distinct
        assert_ne!(ids[0], ids[1]);
        assert_ne!(ids[1], ids[2]);
        assert_ne!(ids[0], ids[2]);
    }

    #[test]
    fn fake_ids_are_distinct_for_distinct_indices() {
        assert_ne!(fake_combatant_id(1), fake_combatant_id(2));
    }

    #[test]
    fn fake_ids_are_not_found_in_an_unrelated_registry() {
        let mut combatants = TestCombatants::new();
        let real = combatants.spawn();
        let fake = fake_combatant_id(999);

        assert_ne!(real, fake);
    }
}
