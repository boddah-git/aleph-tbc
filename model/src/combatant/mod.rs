use num_traits::ToPrimitive;
use serde::{Deserialize, Serialize};

pub mod eq;
pub mod getters;
pub mod ord;
#[cfg(feature = "mutable")]
pub mod setters;

use crate::{
    combat_stats::{CombatStats, HP, Poise, SP},
    effect::bank::EffectBank,
    enums::{attribute_type::Attributes, stat_type::StatType},
    spell::SpellId,
};

pub type CombatantId = u32;

/// Core combat entity representing a fighter in battle
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Combatant {
    pub(crate) id: CombatantId,

    // Current combat state
    pub(crate) current_hp: HP,
    pub(crate) current_sp: SP,
    pub(crate) current_poise: Poise,

    // Core stats and abilities
    pub(crate) stats: CombatStats,
    pub(crate) spells: Vec<SpellId>,
    pub(crate) attributes: Option<Attributes>,

    // Effect system integration
    pub(crate) effect_bank: EffectBank,
}

impl Combatant {
    /// Creates a new combatant with the given parameters
    pub fn new(
        id: CombatantId,
        stats: CombatStats,
        spells: Vec<SpellId>,
        attributes: Option<Attributes>,
    ) -> Self {
        let current_hp = stats.get_stat_value(StatType::MaxHp).to_u32().unwrap();
        let current_sp = stats.get_stat_value(StatType::MaxSp).to_u32().unwrap();
        let current_poise = stats.get_stat_value(StatType::MaxPoise).into();

        Self {
            id,
            current_hp,
            current_sp,
            current_poise,
            stats,
            spells,
            attributes,
            effect_bank: EffectBank::new(),
        }
    }
}
