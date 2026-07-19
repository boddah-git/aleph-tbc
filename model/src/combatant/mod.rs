use getset::{CopyGetters, Getters, MutGetters};
use serde::{Deserialize, Serialize};

pub mod eq;

use crate::
    spell::SpellId
;

pub type CombatantId = u32;

/// Core combat entity representing a fighter in battle
#[derive(Debug, Clone, Serialize, Deserialize, Getters, CopyGetters, MutGetters)]
pub struct Combatant {
    #[get_copy = "pub"]
    pub(crate) id: CombatantId,

}

impl Combatant {
    pub fn new(id: CombatantId) -> Self {
        Self { id }
    }
}

