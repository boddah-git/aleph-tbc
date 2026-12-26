pub mod entry;
pub mod id;
pub mod storage;

use aleph_core::ids::CombatantId;
use std::hash::Hash;

use rustc_hash::FxHashMap;
use slotmap::SecondaryMap;
use smallvec::SmallVec;

use crate::{
    domain::modifier::{
        entry::ModifierEntry,
        id::RpgStatId,
        storage::{StatStorage, rpg::RpgStatStorage},
    },
    error::StatError,
    interface::{RemovalResult, StatDomain, StatResult},
    model::{
        modifier::{ModifierDefinition, ModifierId, ModifierType},
        operation::Operation,
    },
};

// Inner map keyed by ModifierId typically has very few entries per
// combatant, so FxHashMap there is fine. The expensive one — keyed by
// CombatantId — is now a slotmap SecondaryMap: direct-indexed, O(1), no
// hashing, and safe against stale/reused ids.
type ModifierTracker<K> = SecondaryMap<CombatantId, FxHashMap<ModifierId, ModifierEntry<K>>>;

/// A [`StatDomain`] that applies stackable modifiers to stored stats.
pub struct ModifierStatDomain<K = RpgStatId, S = RpgStatStorage>
where
    S: StatStorage<K>,
    K: Copy + Eq + Hash,
{
    tracker: ModifierTracker<K>,
    combatants: SecondaryMap<CombatantId, S>,
}

impl<K, S> StatDomain for ModifierStatDomain<K, S>
where
    S: StatStorage<K>,
    K: Copy + Eq + Hash,
{
    type StatId = K;

    fn add_modifier(
        &mut self,
        combatant: CombatantId,
        modifier: ModifierId,
        stat_types: &[K],
        definition: ModifierDefinition,
    ) -> StatResult<()> {
        if self.contains_modifier(combatant, modifier) {
            return Err(StatError::ModifierAlreadyPresent(modifier));
        }

        if stat_types.is_empty() {
            return Err(StatError::NoStatsForModifier);
        }

        let affected_stats = SmallVec::from_slice(stat_types);

        let kind = definition.modifier();
        if let ModifierType::Additive(value) | ModifierType::Multiplicative(value) = kind
            && !value.is_finite()
        {
            return Err(StatError::InvalidValue);
        }

        let storage = self.get_storage_mut(combatant)?;
        // Check every stat first, so that a failure leaves nothing half applied.
        if stat_types
            .iter()
            .any(|&stat| storage.get_value(stat).is_none())
        {
            return Err(StatError::StatNotFound);
        }
        Self::apply_to_stats(storage, kind, &affected_stats, Operation::Add(1));

        self.tracker_entry(combatant)
            .insert(modifier, ModifierEntry::new(definition, 1, affected_stats));

        Ok(())
    }

    fn remove_modifier(
        &mut self,
        combatant: CombatantId,
        modifier: ModifierId,
    ) -> StatResult<RemovalResult> {
        self.get_storage(combatant)?;

        let entry = self
            .tracker
            .get_mut(combatant)
            .and_then(|mods| mods.remove(&modifier))
            .ok_or(StatError::ModifierNotFound(modifier))?;

        let kind = entry.definition.modifier();
        let storage = self.get_storage_mut(combatant)?;
        Self::apply_to_stats(
            storage,
            kind,
            &entry.affected_stats,
            Operation::Remove(entry.stacks),
        );

        self.prune_if_empty(combatant);

        Ok(RemovalResult::Removed)
    }

    fn add_stacks(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        stacks: usize,
    ) -> StatResult<usize> {
        self.get_storage(combatant)?;

        let (kind, affected, diff, new_stacks) = {
            let entry = self.get_modifier_entry_mut(combatant, id)?;

            if let Some(max) = entry.definition.max_stacks()
                && entry.stacks == max
            {
                return Err(StatError::MaxStacksReached(entry.stacks));
            }

            let old = entry.stacks;
            let new = match entry.definition.max_stacks() {
                Some(max) => max.min(old.saturating_add(stacks)),
                None => old.saturating_add(stacks),
            };
            let diff = new - old;

            entry.stacks = new;

            (
                entry.definition.modifier(),
                entry.affected_stats.clone(),
                diff,
                new,
            )
        };

        if diff == 0 {
            return Ok(new_stacks);
        }

        let storage = self.get_storage_mut(combatant)?;
        Self::apply_to_stats(storage, kind, &affected, Operation::Add(diff));

        Ok(new_stacks)
    }

    fn remove_stacks(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        stacks: usize,
    ) -> StatResult<RemovalResult> {
        self.get_storage(combatant)?;

        let (kind, affected, diff, new_stacks) = {
            let entry = self.get_modifier_entry_mut(combatant, id)?;

            let old = entry.stacks;
            let new = old.saturating_sub(stacks);
            let diff = old - new;

            entry.stacks = new;

            (
                entry.definition.modifier(),
                entry.affected_stats.clone(),
                diff,
                new,
            )
        };

        let storage = self.get_storage_mut(combatant)?;
        Self::apply_to_stats(storage, kind, &affected, Operation::Remove(diff));

        if new_stacks == 0 {
            self.remove_tracked_modifier(combatant, id);
            Ok(RemovalResult::Removed)
        } else {
            Ok(RemovalResult::StillPresent(new_stacks))
        }
    }

    fn get_stat(&self, combatant: CombatantId, stat: Self::StatId) -> StatResult<f64> {
        self.get_storage(combatant)?
            .get_value(stat)
            .ok_or(StatError::StatNotFound)
    }
}

impl<K, S> ModifierStatDomain<K, S>
where
    S: StatStorage<K>,
    K: Copy + Eq + Hash,
{
    pub fn new<I>(combatants: I) -> Self
    where
        I: IntoIterator<Item = (CombatantId, S)>,
    {
        Self {
            tracker: SecondaryMap::new(),
            combatants: combatants.into_iter().collect(),
        }
    }

    fn apply_to_stats(storage: &mut S, kind: ModifierType, stats: &[K], operation: Operation) {
        for &stat in stats {
            if let Some(stat) = storage.get_stat_mut(stat) {
                stat.apply_operation(kind, operation);
            }
        }
    }

    fn contains_modifier(&self, combatant: CombatantId, modifier: ModifierId) -> bool {
        self.tracker
            .get(combatant)
            .is_some_and(|mods| mods.contains_key(&modifier))
    }

    fn tracker_entry(
        &mut self,
        combatant: CombatantId,
    ) -> &mut FxHashMap<ModifierId, ModifierEntry<K>> {
        self.tracker
            .entry(combatant)
            .expect("the caller already resolved this id to a live storage")
            .or_default()
    }

    fn get_modifier_entry_mut(
        &mut self,
        combatant: CombatantId,
        modifier: ModifierId,
    ) -> StatResult<&mut ModifierEntry<K>> {
        self.tracker
            .get_mut(combatant)
            .and_then(|mods| mods.get_mut(&modifier))
            .ok_or(StatError::ModifierNotFound(modifier))
    }

    fn prune_if_empty(&mut self, combatant: CombatantId) {
        if self
            .tracker
            .get(combatant)
            .is_some_and(|mods| mods.is_empty())
        {
            self.tracker.remove(combatant);
        }
    }

    fn remove_tracked_modifier(&mut self, combatant: CombatantId, modifier: ModifierId) {
        let mods = self
            .tracker
            .get_mut(combatant)
            .expect("combatant tracker missing");

        mods.remove(&modifier);

        if mods.is_empty() {
            self.tracker.remove(combatant);
        }
    }

    fn get_storage(&self, combatant: CombatantId) -> StatResult<&S> {
        self.combatants
            .get(combatant)
            .ok_or(StatError::CombatantNotFound(combatant))
    }

    fn get_storage_mut(&mut self, combatant: CombatantId) -> StatResult<&mut S> {
        self.combatants
            .get_mut(combatant)
            .ok_or(StatError::CombatantNotFound(combatant))
    }
}
