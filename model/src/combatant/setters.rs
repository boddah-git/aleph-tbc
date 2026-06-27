
use delegate::delegate;

use crate::{
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::Stat,
};

impl Combatant {
    delegate! {
        to self.stats {
            // pub fn track_modifier(&mut self, modifier: ModifierId, stat_type: StatType); // TODO delete
            // pub fn untrack_modifier(&mut self, modifier: &ModifierId) -> Option<HashSet<StatType>>; // TODO delete
            // pub fn untrack_modifier_stat(&mut self, modifier_id: &ModifierId, stat_type: &StatType); // TODO delete
            pub fn get_stat_mut(&mut self, stat_type: StatType) -> &mut Stat;
        }
    }
}
