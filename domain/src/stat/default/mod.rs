pub mod id;
pub mod stats;

use std::collections::HashMap;

use interfaces::{
    domain::stat::{RemovalResult, StatDomain}, error::stat_error::{StatError::{self}, StatResult},
};
use model::{
    combatant::CombatantId, stat::modifier::{Modifier, ModifierId},
};
use smallvec::SmallVec;

use crate::stat::default::{id::StatId, stats::Stats};

type ModifierTracker = HashMap<(CombatantId, ModifierId), SmallVec<[StatId; 4]>>;

pub struct DefaultStatDomain {
    tracker: ModifierTracker,
    combatants: HashMap<CombatantId, Stats>
}

impl StatDomain for DefaultStatDomain {
    type StatId = StatId;

    fn add_modifier(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        stat_types: &[StatId],
        modifier: Modifier,
    ) -> StatResult<()> {
        if self.tracker.contains_key(&(combatant, id)) {
            return Err(StatError::ModifierAlreadyPresent(id));
        }

        if stat_types.is_empty() {
            return Err(StatError::NoStatsForModifier());
        }

        let mut set = SmallVec::new();

        for &stat_type in stat_types {
            assert!(!set.contains(&stat_type));
            let stat = self.get_mut(combatant)?.get_stat_mut(stat_type);

            stat.insert_modifier(id, modifier);
            set.push(stat_type);
        }

        self.tracker.insert((combatant, id), set);

        Ok(())
    }

    fn remove_modifier(
        &mut self,
        combatant: CombatantId,
        modifier: ModifierId,
    ) -> StatResult<RemovalResult> {
        let pair = (combatant, modifier);
        
        if let Some(set) = self.tracker.remove(&pair) {
            for stat_type in set {
                self.get_mut(combatant)?.get_stat_mut(stat_type).remove_modifier(&modifier);
            }
            Ok(RemovalResult::Removed)
        } else {
            Err(StatError::ModifierNotFound(modifier))
        }
    }
    
    fn add_stacks(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        stacks: usize,
    ) -> StatResult<usize> {
        let pair = (combatant, id);
        
        let stat_types = self.tracker.get(&pair)
            .ok_or(StatError::ModifierNotFound(id))?
            .clone();
    
        let stats = self.get_mut(combatant)?;
        let mut new_stacks = None;

        for stat_type in stat_types {
            let stat = stats.get_stat_mut(stat_type);
            let m = stat.get_modifier(id).expect("Tracker and StatModifiers do not match");
            if Some(m.stacks()) == m.max_stacks() {
                return Err(StatError::MaxStacksReached { current: m.stacks() });
            }

            let local_stacks = stat.add_stacks(&id, stacks).expect("Tracker and StatModifiers do not match");

            match new_stacks {
                Some(expected) => assert_eq!(expected, local_stacks),
                None => new_stacks = Some(local_stacks),
            };
        }

        Ok(new_stacks.expect("Tracker and StatModifiers do not match"))
        
    }
    
    fn remove_stacks(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        stacks: usize
    ) -> StatResult<RemovalResult> {
        let pair = (combatant, id);

        let stat_types = self.tracker.get(&pair)
            .ok_or(StatError::ModifierNotFound(id))?
            .clone();
    
        let stats = self.get_mut(combatant)?;

        let mut new_stacks = None;

        for stat_type in stat_types {
            let local_stacks = stats.get_stat_mut(stat_type).remove_stacks(&id, stacks).expect("Tracker and StatModifiers do not match");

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

        
    }
    
    fn get_stat(
        &self,
        combatant: CombatantId,
        stat: Self::StatId
    ) -> StatResult<f64> {
        Ok(self.get(combatant)?.get_value(stat))
    }
}

impl DefaultStatDomain {
    pub fn new<I>(combatants: I) -> Self
    where
        I: IntoIterator<Item = (CombatantId, Stats)>,
    {
        Self {
            tracker: HashMap::new(),
            combatants: combatants.into_iter().collect(),
        }
    }

    fn get(&self, combatant: CombatantId) -> StatResult<&Stats> {
        self.combatants
            .get(&combatant)
            .ok_or_else(|| StatError::CombatantNotFound(combatant))
    }

    fn get_mut(&mut self, combatant: CombatantId) -> StatResult<&mut Stats> {
        self.combatants
            .get_mut(&combatant)
            .ok_or_else(|| StatError::CombatantNotFound(combatant))
    }
}