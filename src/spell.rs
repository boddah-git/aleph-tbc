use serde::{Deserialize, Serialize};

use crate::{trigger::TriggerType};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spell {
    pub id: SpellID,
    pub target_type: TargetType,    
    pub spell_type: SpellType,
}

/// An effect is an Event Listener
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Effect {
    pub id: EffectID,
    pub remaining_turns: Option<u32>,           // Can have infinite turns (mainly caused by passives or items)
    pub triggers: Option<Vec<TriggerType>>,     // List of triggers listened by the Effect
    pub data: serde_json::Value,                // ? Maybe unnecessary
}

pub type SpellID = String;                      // ? Maybe use int
pub type EffectID = String;                     // ? Maybe use int

pub const SPELL_TYPE_COUNT: usize = 13;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[repr(usize)]
pub enum DamageType {
    Slash = 0,
    Pierce,
    Blunt,
    Thaumaturgy,
    Theurgy,
    Goetia,
    Support,
    Poison,
    Bleed,
    Burn,
    Frost,
    Zahir,
    Sleep,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TargetType {
    SelfOnly,
    Ally,
    Enemy,
    MultipleAllies,
    MultipleEnemies,
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SpellType {
    Active,
    Passive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScalingType {
    S,
    A,
    B,
    C,
    D,
    E,
}
