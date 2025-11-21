use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use crate::{
    combat_stats::{CombatStats, HP, Poise, SP},
    effect::Effect,
    enums::{attribute_type::Attributes, event_type::EventType},
    identifiers::{CombatantId, EffectId, SpellId},
};

/// Core combat entity representing a fighter in battle
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Combatant {
    pub id: CombatantId,

    // Current combat state
    pub current_hp: HP,
    pub current_sp: SP,
    pub current_poise: Poise,

    // Core stats and abilities
    pub stats: CombatStats,
    pub spells: Vec<SpellId>,
    pub attributes: Option<Attributes>,

    // Effect system integration
    pub active_effects: HashMap<EffectId, Effect>,
    pub effect_triggers: HashMap<EventType, HashSet<EffectId>>,
}

impl Combatant {
    /// Creates a new combatant with the given parameters
    pub fn new(
        id: CombatantId,
        stats: CombatStats,
        spells: Vec<SpellId>,
        attributes: Option<Attributes>,
    ) -> Self {
        let current_hp = stats.max_hp.calculate();
        let current_sp = stats.max_sp.calculate();
        let current_poise = stats.max_poise.calculate();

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

    /// Checks if the combatant is alive
    pub fn is_alive(&self) -> bool {
        self.current_hp > 0
    }

    /// Checks if the combatant is at full health
    pub fn is_at_full_health(&self) -> bool {
        self.current_hp >= self.stats.max_hp.calculate()
    }

    /// Gets the combatant's maximum HP
    pub fn max_hp(&self) -> HP {
        self.stats.max_hp.calculate()
    }

    pub fn max_sp(&self) -> SP {
        self.stats.max_sp.calculate()
    }

    pub fn max_poise(&self) -> Poise {
        self.stats.max_poise.calculate()
    }

    /// Gets effects that should trigger for a specific event
    pub fn get_effects_for_trigger(&self, trigger: &EventType) -> Option<HashSet<EffectId>> {
        self.effect_triggers.get(trigger).cloned()
    }
}

impl PartialEq for Combatant {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Combatant {}

impl PartialOrd for Combatant {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Combatant {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.stats
            .cast_speed
            .calculate()
            .cmp(&other.stats.cast_speed.calculate())
    }
}
