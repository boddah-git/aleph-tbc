use std::collections::HashSet;

use delegate::delegate;

use crate::{
    combat_stats::{HP, Poise, SP},
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::{Stat, modifier::ModifierId},
};

impl Combatant {
    delegate! {
        to self.stats {
            pub fn track_modifier(&mut self, modifier: ModifierId, stat_type: StatType);
            pub fn stat_mut(&mut self, stat: &StatType) -> &mut Stat;
            pub fn untrack_modifier(&mut self, modifier: &ModifierId) -> Option<HashSet<StatType>>;
            pub fn untrack_modifier_stat(&mut self, modifier_id: &ModifierId, stat_type: &StatType);
        }

        to self.vitals {
            #[call(set_hp)]
            pub fn set_current_hp(&mut self, value: HP);

            #[call(set_sp)]
            pub fn set_current_sp(&mut self, value: SP);

            #[call(set_poise)]
            pub fn set_current_poise(&mut self, value: Poise);
        }
    }
}
