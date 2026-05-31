use std::collections::HashSet;

use crate::{
    combat_stats::CombatStats,
    enums::stat_type::StatType,
    stat::modifier::ModifierId,
};

impl CombatStats {
    pub(crate) fn track_modifier(&mut self, modifier_id: ModifierId, stat_type: StatType) {
        self.modifier_tracker
            .entry(modifier_id)
            .or_insert_with(HashSet::new)
            .insert(stat_type);
    }

    pub(crate) fn untrack_modifier(
        &mut self,
        modifier_id: &ModifierId,
    ) -> Option<HashSet<StatType>> {
        self.modifier_tracker.remove(modifier_id)
    }

    pub(crate) fn untrack_modifier_stat(&mut self, modifier_id: &ModifierId, stat_type: &StatType) {
        if let Some(set) = self.modifier_tracker.get_mut(modifier_id) {
            set.remove(stat_type);
        }
    }
}
