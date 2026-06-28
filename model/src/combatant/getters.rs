
use delegate::delegate;

use crate::{
    combatant::Combatant,
    enums::stat_type::StatType,
};

impl Combatant {
    delegate! {
        to self.vitals {
            pub fn is_alive(&self) -> bool;
        }

        to self.stats {
            pub fn stat_value(&self, stat: StatType) -> f64;
        }

    }
}
