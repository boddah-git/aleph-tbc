use crate::{
    combat_stats::{HP, Poise, SP},
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::Stat,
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

    pub fn get_stat_mut(&mut self, stat: StatType) -> &mut Stat {
        self.stats.get_stat_mut(stat)
    }
}
