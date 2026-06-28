
use crate::{
    combat_stats::CombatStats,
    enums::stat_type::StatType,
    stat::Stat,
};

impl CombatStats {
    pub fn get_stat_mut(&mut self, stat_type: StatType) -> &mut Stat {
        match stat_type {
            StatType::VitalCapacity(idx) => &mut self.vital_capacities[idx as usize],
            StatType::Stat(idx) => &mut self.stats[idx],
            StatType::Proficiency(idx) => &mut self.proficiency[idx as usize],
            StatType::Vs(idx) => &mut self.vs[idx as usize],
        }
    }
}
