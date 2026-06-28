
use delegate::delegate;

use crate::{
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::Stat,
};

impl Combatant {
    delegate! {
        to self.stats {
            pub fn get_stat_mut(&mut self, stat_type: StatType) -> &mut Stat;
        }
    }
}
