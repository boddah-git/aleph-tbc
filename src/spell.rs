use serde::{Deserialize, Serialize};

use crate::{combatant::AttributeType, game_state::TriggerType};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spell {
    pub id: SpellID,
    pub target_type: TargetType,
    pub spell_type: SpellType,
    pub scaling: Vec<ScalingFactor>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScalingFactor {
    pub stat: AttributeType,
    pub multiplier: ScalingType,
}

/// An effect is an Event Listener, whenever a trigger happens
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Effect {
    pub id: EffectID,
    pub remaining_turns: Option<u32>,
    pub triggers: Option<Vec<TriggerType>>,
    pub data: serde_json::Value,
}

pub type SpellID = String;
pub type EffectID = String;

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


