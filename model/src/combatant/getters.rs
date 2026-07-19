
use delegate::delegate;

use crate::
    combatant::Combatant
;

impl Combatant {
    delegate! {
        to self.vitals {
            pub fn is_alive(&self) -> bool;
        }
    }
}
