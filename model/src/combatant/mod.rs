use num_traits::ToPrimitive;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub mod eq;
pub mod getters;
pub mod ord;

use crate::{
    combat_stats::{CombatStats, HP, Poise, SP},
    effect::{Effect, EffectId},
    enums::{attribute_type::Attributes, event_type::EventType, stat_type::StatType},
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
    pub(crate) active_effects: HashMap<EffectId, Effect>,
    pub(crate) effect_triggers: HashMap<EventType, HashSet<EffectId>>,
}

impl Combatant {
    /// Creates a new combatant with the given parameters
    pub fn new(
        id: CombatantId,
        stats: CombatStats,
        spells: Vec<SpellId>,
        attributes: Option<Attributes>,
    ) -> Self {
        let current_hp = stats.get_value(StatType::MaxHp).to_u32().unwrap();
        let current_sp = stats.get_value(StatType::MaxSp).to_u32().unwrap();
        let current_poise = stats.get_value(StatType::MaxPoise).into();

        Self {
            id,
            current_hp,
            current_sp,
            current_poise,
            stats,
            spells,
            attributes,
            active_effects: HashMap::new(),
            effect_triggers: HashMap::new(),
        }
    }
}
