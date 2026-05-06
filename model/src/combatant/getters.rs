use std::collections::HashSet;

use delegate::delegate;

use crate::{
    combat_stats::{HP, Poise, SP},
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::modifier::ModifierId,
};

impl Combatant {
    pub fn is_alive(&self) -> bool {
        self.vitals.hp > 0
    }

    delegate! {
        to self.stats {
            pub fn stat_value(&self, stat: StatType) -> f64;
            pub fn tracked_modifier_stats(&self, id: &ModifierId) -> Option<&HashSet<StatType>>;
        }

        to self.vitals {
            #[call(hp)]
            pub fn current_hp(&self) -> HP;

            #[call(sp)]
            pub fn current_sp(&self) -> SP;

            #[call(poise)]
            pub fn current_poise(&self) -> Poise;
        }
    }
}
