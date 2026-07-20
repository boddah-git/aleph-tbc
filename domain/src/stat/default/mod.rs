pub mod id;
pub mod storage;
pub mod entry;

use std::hash::Hash;

use interfaces::{
    domain::stat::{RemovalResult, StatDomain}, error::stat_error::{StatError::{self}, StatResult},
};
use model::{
    combatant::CombatantId, stat::{modifier::{self, ModifierDefinition, ModifierId}, operation::Operation},
};
use rustc_hash::FxHashMap;
use smallvec::SmallVec;

use crate::stat::default::{entry::ModifierEntry, id::DefaultStatId, storage::{StatStorage, default::DefaultStatStorage}};

type ModifierTracker<K> = FxHashMap<
    CombatantId,
    FxHashMap<ModifierId, ModifierEntry<K>>
>;

pub struct DefaultStatDomain<K = DefaultStatId, S = DefaultStatStorage> 
where 
    S: StatStorage<K>,
    K: Copy + Eq + Hash
{
    tracker: ModifierTracker<K>,
    combatants: FxHashMap<CombatantId, S>
}

impl<K,S> StatDomain for DefaultStatDomain<K,S> 
where
    S: StatStorage<K>,
    K: Copy + Eq + Hash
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
            return Err(StatError::NoStatsForModifier());
        }

        let mut set = SmallVec::new();
        let storage = self.get_storage_mut(combatant)?;

        for &stat_type in stat_types {
            storage.get_stat_mut(stat_type)
                .apply_operation(
                    definition.modifier(),
                    Operation::Add(1),
                );

            set.push(stat_type);
        }

        self.tracker.entry(combatant).or_default()
            .insert(modifier, ModifierEntry::new(definition, 1, set));

        Ok(())
    }

    fn remove_modifier(
        &mut self,
        combatant: CombatantId,
        modifier: ModifierId,
    ) -> StatResult<RemovalResult> {
        let entry = self
            .tracker
            .get_mut(&combatant)
            .and_then(|mods| mods.remove(&modifier))
            .ok_or(StatError::ModifierNotFound(modifier))?;

        let storage = self.get_storage_mut(combatant)?;

        for &stat in &entry.affected_stats {
            storage
                .get_stat_mut(stat)
                .apply_operation(
                    entry.definition.modifier(),
                    Operation::Remove(entry.stacks),
                );
        }

        if self
            .tracker
            .get(&combatant)
            .is_some_and(|mods| mods.is_empty())
        {
            self.tracker.remove(&combatant);
        }

        Ok(RemovalResult::Removed)
    }
    
    fn add_stacks(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        stacks: usize,
    ) -> StatResult<usize> {
        let (modifier, affected, diff, new_stacks) = {
            let entry = self.get_modifier_entry_mut(combatant, id)?;

            if let Some(max) = entry.definition.max_stacks() {
                if entry.stacks == max {
                    return Err(StatError::MaxStacksReached {
                        current: entry.stacks,
                    });
                }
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

        for stat in affected {
            storage
                .get_stat_mut(stat)
                .apply_operation(
                    modifier,
                    Operation::Add(diff),
                );
        }

        Ok(new_stacks)
    }
    
    fn remove_stacks(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        stacks: usize,
    ) -> StatResult<RemovalResult> {
        let (modifier, affected, diff, new_stacks) = {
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

        for stat in affected {
            storage
                .get_stat_mut(stat)
                .apply_operation(modifier, Operation::Remove(diff));
        }

        if new_stacks == 0 {
            let remove_combatant = {
                let mods = self
                    .tracker
                    .get_mut(&combatant)
                    .expect("combatant tracker missing");

                mods.remove(&id);

                mods.is_empty()
            };

            if remove_combatant {
                self.tracker.remove(&combatant);
            }

            Ok(RemovalResult::Removed)
        } else {
            Ok(RemovalResult::StillPresent(new_stacks))
        }
    }
    
    fn get_stat(
        &self,
        combatant: CombatantId,
        stat: Self::StatId
    ) -> StatResult<f64> {
        Ok(self.get_storage(combatant)?.get_value(stat))
    }
}

impl<K,S> DefaultStatDomain<K,S>
where 
    S: StatStorage<K>,
    K: Copy + Eq + Hash
{
    pub fn new<I>(combatants: I) -> Self
    where
        I: IntoIterator<Item = (CombatantId, S)>,
    {
        Self {
            tracker: FxHashMap::default(),
            combatants: combatants.into_iter().collect(),
        }
    }

    fn contains_modifier(&self, combatant: CombatantId, modifier: ModifierId) -> bool {
        self.tracker
            .get(&combatant)
            .is_some_and(|mods| mods.contains_key(&modifier))
    }

    fn get_modifier_entry_mut(&mut self, combatant: CombatantId, modifier: ModifierId) -> StatResult<&mut ModifierEntry<K>> {
        self.tracker
            .get_mut(&combatant)
            .and_then(|mods| mods.get_mut(&modifier))
            .ok_or(StatError::ModifierNotFound(modifier))
    }

    fn get_storage(&self, combatant: CombatantId) -> StatResult<&S> {
        self.combatants
            .get(&combatant)
            .ok_or_else(|| StatError::CombatantNotFound(combatant))
    }

    fn get_storage_mut(&mut self, combatant: CombatantId) -> StatResult<&mut S> {
        self.combatants
            .get_mut(&combatant)
            .ok_or_else(|| StatError::CombatantNotFound(combatant))
    }
}