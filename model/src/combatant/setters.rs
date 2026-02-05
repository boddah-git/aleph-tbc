use std::collections::HashSet;

use crate::{
    combat_stats::{HP, Poise, SP},
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::{Stat, modifier::ModifierId},
};

impl Combatant {
    pub fn set_current_hp(&mut self, value: HP) {
        self.current_hp = value;
    }

    pub fn set_current_sp(&mut self, value: SP) {
        self.current_sp = value;
    }

    pub fn set_current_poise(&mut self, value: Poise) {
        self.current_poise = value;
    }

    pub fn get_stat_mut(&mut self, stat: &StatType) -> &mut Stat {
        self.stats.get_stat_mut(stat)
    }

    pub fn track_modifier(&mut self, modifier: ModifierId, stat_type: StatType) {
        self.stats.track_modifier(modifier, stat_type);
    }

    pub fn untrack_modifier(&mut self, modifier: &ModifierId) -> Option<HashSet<StatType>> {
        self.stats.untrack_modifier(modifier)
    }

    pub fn untrack_modifier_stat(&mut self, modifier_id: &ModifierId, stat_type: &StatType) {
        self.stats.untrack_modifier_stat(modifier_id, stat_type);
    }
}
