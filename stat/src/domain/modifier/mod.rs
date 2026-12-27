pub mod entry;

use aleph_core::ids::CombatantId;
use rustc_hash::FxHashMap;
use slotmap::SecondaryMap;
use std::collections::hash_map::Entry;

use crate::{
    domain::modifier::entry::ModifierEntry,
    error::StatError,
    interface::{RemovalResult, StatDomain, StatResult},
    model::{
        Stat,
        modifier::{ModifierDefinition, ModifierId, ModifierType},
        operation::Operation,
    },
};

struct TrackedStat {
    stat: Stat,
    modifiers: FxHashMap<ModifierId, ModifierEntry>,
}

/// A [`StatDomain`] that applies stackable modifiers to a stored [`Stat`].
pub struct ModifierStatDomain {
    combatants: SecondaryMap<CombatantId, TrackedStat>,
}

impl ModifierStatDomain {
    pub fn new(combatants: impl IntoIterator<Item = (CombatantId, Stat)>) -> Self {
        Self {
            combatants: combatants
                .into_iter()
                .map(|(id, stat)| {
                    let modifiers = FxHashMap::default();
                    (id, TrackedStat { stat, modifiers })
                })
                .collect(),
        }
    }

    fn tracked_mut(&mut self, combatant: CombatantId) -> StatResult<&mut TrackedStat> {
        self.combatants
            .get_mut(combatant)
            .ok_or(StatError::CombatantNotFound(combatant))
    }
}

impl StatDomain for ModifierStatDomain {
    fn get(&self, combatant: CombatantId) -> StatResult<f64> {
        self.combatants
            .get(combatant)
            .map(|tracked| tracked.stat.value())
            .ok_or(StatError::CombatantNotFound(combatant))
    }

    fn add_modifier(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        definition: ModifierDefinition,
    ) -> StatResult<()> {
        let kind = definition.modifier();
        if let ModifierType::Additive(value) | ModifierType::Multiplicative(value) = kind
            && !value.is_finite()
        {
            return Err(StatError::InvalidValue);
        }

        let TrackedStat { stat, modifiers } = self.tracked_mut(combatant)?;
        let Entry::Vacant(slot) = modifiers.entry(id) else {
            return Err(StatError::ModifierAlreadyPresent(id));
        };

        stat.apply_operation(kind, Operation::Add(1));
        slot.insert(ModifierEntry {
            definition,
            stacks: 1,
        });

        Ok(())
    }

    fn add_stacks(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        stacks: usize,
    ) -> StatResult<usize> {
        let TrackedStat { stat, modifiers } = self.tracked_mut(combatant)?;
        let entry = modifiers
            .get_mut(&id)
            .ok_or(StatError::ModifierNotFound(id))?;

        let max = entry.definition.max_stacks().unwrap_or(usize::MAX);
        if entry.definition.max_stacks() == Some(entry.stacks) {
            return Err(StatError::MaxStacksReached(entry.stacks));
        }

        let new = max.min(entry.stacks.saturating_add(stacks));
        let added = new - entry.stacks;
        if added > 0 {
            stat.apply_operation(entry.definition.modifier(), Operation::Add(added));
            entry.stacks = new;
        }

        Ok(new)
    }

    fn remove_modifier(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
    ) -> StatResult<RemovalResult> {
        let TrackedStat { stat, modifiers } = self.tracked_mut(combatant)?;
        let entry = modifiers
            .remove(&id)
            .ok_or(StatError::ModifierNotFound(id))?;

        stat.apply_operation(entry.definition.modifier(), Operation::Remove(entry.stacks));

        Ok(RemovalResult::Removed)
    }

    fn remove_stacks(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        stacks: usize,
    ) -> StatResult<RemovalResult> {
        let TrackedStat { stat, modifiers } = self.tracked_mut(combatant)?;
        let entry = modifiers
            .get_mut(&id)
            .ok_or(StatError::ModifierNotFound(id))?;

        let removed = entry.stacks.min(stacks);
        stat.apply_operation(entry.definition.modifier(), Operation::Remove(removed));
        entry.stacks -= removed;

        if entry.stacks == 0 {
            modifiers.remove(&id);
            Ok(RemovalResult::Removed)
        } else {
            Ok(RemovalResult::StillPresent(entry.stacks))
        }
    }
}
