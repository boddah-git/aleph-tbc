use std::collections::HashSet;

use crate::{
    combat_stats::{HP, Poise, SP},
    combatant::{Combatant, CombatantId},
    effect::bank::EffectBank,
    enums::stat_type::StatType,
    stat::modifier::ModifierId,
};

impl Combatant {
    pub fn get_id(&self) -> CombatantId {
        self.id
    }

    pub fn get_current_hp(&self) -> HP {
        self.current_hp
    }

    pub fn get_current_sp(&self) -> SP {
        self.current_sp
    }

    pub fn get_current_poise(&self) -> Poise {
        self.current_poise
    }

    pub fn get_effect_bank(&self) -> &EffectBank {
        &self.effect_bank
    }

    pub fn is_alive(&self) -> bool {
        self.current_hp > 0
    }

    pub fn get_stat(&self, stat: StatType) -> f64 {
        self.stats.get_stat_value(stat)
    }

    pub fn get_tracked_modifier_stats(&self, id: &ModifierId) -> Option<&HashSet<StatType>> {
        self.stats.get_tracked_modifier_stats(id)
    }
}
