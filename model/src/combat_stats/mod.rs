use std::collections::{HashMap, HashSet};

use getset::MutGetters;
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;

use crate::{
    enums::stat_type::StatType,
    stat::{MAX_STATS, Stat, ToStat, modifier::ModifierId}, vitals::{MAX_VITALS, Vital},
};

#[cfg(feature = "mutable")]
mod setters;

pub type ModifierTracker = HashMap<ModifierId, HashSet<StatType>>;
pub type VitalCapacitiesArray = SmallVec<[Stat; MAX_VITALS]>;
pub type StatsArray = SmallVec<[Stat; MAX_STATS]>;
pub type DamageTypeArray = Vec<Stat>;

/// Core combat statistics for a combatant
#[derive(Debug, Clone, Serialize, Deserialize, MutGetters)]
pub struct CombatStats {
    pub(crate) vital_capacities: VitalCapacitiesArray,

    pub(crate) stats: StatsArray,

    pub(crate) proficiency: DamageTypeArray, // Damage Dealt Multiplier

    pub(crate) vs: DamageTypeArray,          // Damage Received Divider

    // pub(crate) modifier_tracker: ModifierTracker, // TODO delete
}

impl CombatStats {
    pub fn new(
        vitals: &[Vital],
        stats: &[f64],
        proficiency: &[f64],
        vs: &[f64],
    ) -> Self {
        CombatStats {
            vital_capacities: vitals.iter().map(|x| x.to_stat()).collect(),
            stats: stats.iter().map(|x| x.to_stat()).collect(),
            proficiency: proficiency.iter().map(|x| x.to_stat()).collect(),
            vs: vs.iter().map(|x| x.to_stat()).collect(),
            // modifier_tracker: HashMap::new(), // TODO delete
        }
    }

    pub fn stat_value(&self, stat: StatType) -> f64 {
        let out = match stat {
            StatType::VitalCapacity(vital) => &self.vital_capacities[vital as usize],
            StatType::Stat(stat) => &self.stats[stat as usize],
            StatType::Proficiency(damage_type) => &self.proficiency[damage_type as usize],
            StatType::Vs(damage_type) => &self.vs[damage_type as usize],
        };

        out.value()
    }

    // pub fn tracked_modifier_stats(&self, id: &ModifierId) -> Option<&HashSet<StatType>> { // TODO delete
    //     self.modifier_tracker.get(&id)
    // }
}


