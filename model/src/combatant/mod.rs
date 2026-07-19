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

    // Core stats and abilities
    // pub(crate) stats: CombatStats,
    pub(crate) spells: Vec<SpellId>,

}

impl Combatant {
    pub fn new(id: CombatantId, spells: Vec<SpellId>) -> Self {
        Self { id, spells }
    }
}

