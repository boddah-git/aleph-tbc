use getset::{CopyGetters, Getters};
use num_traits::ToPrimitive;
use serde::{Deserialize, Serialize};

pub mod eq;
pub mod getters;
pub mod ord;
#[cfg(feature = "mutable")]
pub mod setters;
pub mod vitals;

use crate::{
    combat_stats::CombatStats, combatant::vitals::Vitals, effect::bank::EffectBank,
    enums::stat_type::StatType, spell::SpellId,
};

pub type CombatantId = u32;

/// Core combat entity representing a fighter in battle
#[derive(Debug, Clone, Serialize, Deserialize, Getters, CopyGetters)]
pub struct Combatant {
    #[get_copy = "pub"]
    pub(crate) id: CombatantId,

    // Current combat state
    #[get_copy = "pub"]
    pub(crate) vitals: Vitals,

    // Core stats and abilities
    pub(crate) stats: CombatStats,
    pub(crate) spells: Vec<SpellId>,

    // Effect system integration
    #[get = "pub"]
    pub(crate) effect_bank: EffectBank,
}

impl Combatant {
    /// Creates a new combatant with the given parameters
    pub fn new(id: CombatantId, stats: CombatStats, spells: Vec<SpellId>) -> Self {
        let current_hp = stats.stat_value(StatType::MaxHp).to_u32().unwrap();
        let current_sp = stats.stat_value(StatType::MaxSp).to_u32().unwrap();
        let current_poise = stats.stat_value(StatType::MaxPoise).into();

        Self {
            id,
            vitals: Vitals::new(current_hp, current_sp, current_poise),
            stats,
            spells,
            effect_bank: EffectBank::new(),
        }
    }
}
