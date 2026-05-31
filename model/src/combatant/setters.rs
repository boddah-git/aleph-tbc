use std::collections::HashSet;

use delegate::delegate;

use crate::{
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::modifier::ModifierId,
};

impl Combatant {
    delegate! {
        to self.stats {
            pub fn track_modifier(&mut self, modifier: ModifierId, stat_type: StatType);
            pub fn untrack_modifier(&mut self, modifier: &ModifierId) -> Option<HashSet<StatType>>;
            pub fn untrack_modifier_stat(&mut self, modifier_id: &ModifierId, stat_type: &StatType);
        }
    }
}
