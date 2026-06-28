use getset::{CopyGetters, Getters, MutGetters};
use serde::{Deserialize, Serialize};

pub mod eq;
pub mod getters;
#[cfg(feature = "mutable")]
pub mod setters;

use crate::{
    combat_stats::CombatStats, effect::bank::EffectBank, spell::SpellId, vitals::Vitals
};

pub type CombatantId = u32;

/// Core combat entity representing a fighter in battle
#[derive(Debug, Clone, Serialize, Deserialize, Getters, CopyGetters, MutGetters)]
pub struct Combatant {
    #[get_copy = "pub"]
    pub(crate) id: CombatantId,

    // Current combat state
    #[get = "pub"]
    #[cfg(feature = "mutable")]
    #[get_mut = "pub"]
    pub(crate) vitals: Vitals,

    // Core stats and abilities
    pub(crate) stats: CombatStats,
    pub(crate) spells: Vec<SpellId>,

    // Effect system integration // TODO remove
    #[get = "pub"]
    pub(crate) effect_bank: EffectBank,
}

impl Combatant {
    pub fn new(id: CombatantId, vitals: Vitals, stats: CombatStats, spells: Vec<SpellId>) -> Self {
        Self { id, vitals, stats, spells, effect_bank: EffectBank::new() }
    }
}

