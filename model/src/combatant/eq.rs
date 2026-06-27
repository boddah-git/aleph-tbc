use std::hash::Hash;

use crate::combatant::Combatant;

impl PartialEq for Combatant {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Combatant {}

impl Hash for Combatant {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}