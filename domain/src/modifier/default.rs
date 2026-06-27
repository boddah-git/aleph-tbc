use std::collections::{HashMap, HashSet};

use interfaces::{
    domain::modifier::{ModifierDomain, RemovalAmount, RemovalResult, ModifierScope},
    error::modifier_error::ModifierResult,
};
use model::{
    combatant::{Combatant, CombatantId},
    enums::stat_type::StatType,
    stat::modifier::{Modifier, ModifierId},
};

type ModifierTracker = HashMap<(CombatantId, ModifierId), HashSet<StatType>>;

pub struct DefaultModifierDomain {
    tracker: ModifierTracker,
}

impl ModifierDomain for DefaultModifierDomain {
    fn add_modifier(
        &mut self,
        combatant: &mut Combatant,
        identifier: ModifierId,
        stat_type: StatType,
        modifier: Modifier,
    ) -> ModifierResult<()> {
        let stat = combatant.get_stat_mut(stat_type);

        stat.insert_modifier(identifier, modifier);
        self.track_modifier(combatant.id(), identifier, stat_type);

        Ok(())
    }

    fn remove_modifier(
        &mut self,
        combatant: &mut Combatant,
        id: ModifierId,
        scope: ModifierScope,
        amount: RemovalAmount,
    ) -> ModifierResult<RemovalResult> {
        Ok(match scope {
            ModifierScope::AllStats => {
                self.remove_modifier_from_all_stats(combatant, id, amount)
            }
            ModifierScope::Stat(stat) => {
                self.remove_modifier_from_single_stat(combatant, id, amount, stat)
            }
        })
    }
}

impl DefaultModifierDomain {
    pub fn new() -> Self {
        Self {
            tracker: HashMap::new(),
        }
    }

    fn remove_modifier_from_all_stats(
        &mut self,
        combatant: &mut Combatant,
        id: ModifierId,
        amount: RemovalAmount,
    ) -> RemovalResult {
        let key = (combatant.id(), id);

        let Some(stats) = self.tracker.remove(&key) else {
            return RemovalResult::NotFound;
        };

        let mut still_present = false;

        for stat in stats {
            match self.remove_modifier_from_stat(combatant, id, amount, stat) {
                RemovalResult::StillPresent => {
                    still_present = true;
                    self.track_modifier(combatant.id(), id, stat);
                }
                RemovalResult::Removed | RemovalResult::NotFound => {}
            }
        }

        if still_present {
            RemovalResult::StillPresent
        } else {
            RemovalResult::Removed
        }
    }

    fn remove_modifier_from_single_stat(
        &mut self,
        combatant: &mut Combatant,
        id: ModifierId,
        amount: RemovalAmount,
        stat: StatType,
    ) -> RemovalResult {
        let result = self.remove_modifier_from_stat(combatant, id, amount, stat);

        if matches!(result, RemovalResult::Removed) {
            self.untrack_modifier_stat(combatant.id(), id, &stat);
        }

        result
    }

    fn remove_modifier_from_stat(
        &mut self,
        combatant: &mut Combatant,
        id: ModifierId,
        amount: RemovalAmount,
        stat_type: StatType,
    ) -> RemovalResult {
        let stat = combatant.get_stat_mut(stat_type);

        match amount {
            RemovalAmount::All => {
                if stat.remove_modifier(&id).is_some() {
                    RemovalResult::Removed
                } else {
                    RemovalResult::NotFound
                }
            }

            RemovalAmount::Count(stacks) => match stat.remove_stacks(&id, stacks) {
                None => RemovalResult::NotFound,
                Some(0) => RemovalResult::Removed,
                Some(_) => RemovalResult::StillPresent,
            },
        }
    }

    fn track_modifier(
        &mut self,
        combatant_id: CombatantId,
        modifier_id: ModifierId,
        stat_type: StatType,
    ) {
        self.tracker
            .entry((combatant_id, modifier_id))
            .or_default()
            .insert(stat_type);
    }

    fn untrack_modifier_stat(
        &mut self,
        combatant_id: CombatantId,
        modifier_id: ModifierId,
        stat_type: &StatType,
    ) {
        let key = (combatant_id, modifier_id);

        if let Some(set) = self.tracker.get_mut(&key) {
            set.remove(stat_type);

            if set.is_empty() {
                self.tracker.remove(&key);
            }
        }
    }
}