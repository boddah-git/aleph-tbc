use std::collections::HashSet;

use crate::{
    combat_stats::CombatStats,
    enums::stat_type::StatType,
    stat::{Stat, modifier::ModifierId},
};

impl CombatStats {
    pub fn get_stat_mut(&mut self, stat: &StatType) -> &mut Stat {
        match stat {
            StatType::MaxHp => &mut self.max_hp,
            StatType::MaxSp => &mut self.max_sp,
            StatType::MaxPoise => &mut self.max_poise,
            StatType::Load => &mut self.load,
            StatType::SkillSlots => &mut self.skill_slots,
            StatType::Initiative => &mut self.initiative,
            StatType::Proficiency(damage_type) => &mut self.proficiency[*damage_type as usize],
            StatType::Vs(damage_type) => &mut self.vs[*damage_type as usize],
        }
    }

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
