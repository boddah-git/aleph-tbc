use std::collections::{HashMap, HashSet};

use interfaces::{
    domain::modifier::{ModifierDomain, RemovalResult}, error::modifier_error::{ModifierError, ModifierResult},
};
use model::{
    combatant::{Combatant, CombatantId}, enums::stat_type::StatType, stat::modifier::{Modifier, ModifierId},
};

type ModifierTracker = HashMap<(CombatantId, ModifierId), HashSet<StatType>>;

pub struct DefaultModifierDomain {
    tracker: ModifierTracker,
}

impl ModifierDomain for DefaultModifierDomain {
    fn add_modifier(
        &mut self,
        combatant: &mut Combatant,
        id: ModifierId,
        stat_types: &[StatType],
        modifier: Modifier,
    ) -> ModifierResult<()> {
        if self.tracker.contains_key(&(combatant.id(), id)) {
            return Err(ModifierError::ModifierAlreadyPresent(id));
        }

        if stat_types.is_empty() {
            return Err(ModifierError::NoStatsForModifier());
        }

        let mut set = HashSet::new();

        for &stat_type in stat_types {
            let stat = combatant.get_stat_mut(stat_type);

            stat.insert_modifier(id, modifier);
            set.insert(stat_type);
        }

        self.tracker.insert((combatant.id(), id), set);

        Ok(())
    }

    fn remove_modifier(
        &mut self,
        combatant: &mut Combatant,
        id: ModifierId,
    ) -> ModifierResult<RemovalResult> {
        let pair = (combatant.id(), id);
        
        if let Some(set) = self.tracker.remove(&pair) {
            for stat_type in set {
                combatant.get_stat_mut(stat_type).remove_modifier(&id);
            }
            Ok(RemovalResult::Removed)
        } else {
            Err(ModifierError::ModifierNotFound(id))
        }
    }
    
    fn add_stacks(
        &mut self,
        combatant: &mut Combatant,
        id: ModifierId,
        stacks: usize,
    ) -> ModifierResult<usize> {
        let pair = (combatant.id(), id);

        if let Some(set) = self.tracker.get(&pair) {
            let mut new_stacks = None;

            for stat_type in set {
                let stat = combatant.get_stat_mut(*stat_type);
                let m = stat.get_modifier(id).expect("Tracker and StatModifiers do not match");
                if Some(m.stacks()) == m.max_stacks() {
                    return Err(ModifierError::MaxStacksReached { current: m.stacks() });
                }

                let local_stacks = stat.add_stacks(&id, stacks).expect("Tracker and StatModifiers do not match");

                match new_stacks {
                    Some(expected) => assert_eq!(expected, local_stacks),
                    None => new_stacks = Some(local_stacks),
                };
            }

            Ok(new_stacks.expect("Tracker and StatModifiers do not match"))
        } else {
            Err(ModifierError::ModifierNotFound(id))
        }
    }
    
    fn remove_stacks(
        &mut self,
        combatant: &mut Combatant,
        id: ModifierId,
        stacks: usize
    ) -> ModifierResult<RemovalResult> {
        let pair = (combatant.id(), id);

        if let Some(set) = self.tracker.get(&pair) {
            let mut new_stacks = None;

            for stat_type in set {
                let local_stacks = combatant.get_stat_mut(*stat_type).remove_stacks(&id, stacks).expect("Tracker and StatModifiers do not match");

                match new_stacks {
                    Some(expected) => assert_eq!(expected, local_stacks),
                    None => new_stacks = Some(local_stacks)
                };
            }

            if new_stacks.is_some_and(|x| x == 0) {
                self.tracker.remove(&pair);
                Ok(RemovalResult::Removed)
            } else {
                Ok(RemovalResult::StillPresent(new_stacks.expect("Tracker and StatModifiers do not match")))
            }

        } else {
            Err(ModifierError::ModifierNotFound(id))
        }
    }
}

impl DefaultModifierDomain {
    pub fn new() -> Self {
        Self {
            tracker: HashMap::new(),
        }
    }
}