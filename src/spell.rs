use serde::{Deserialize, Serialize};

use crate::combatant::Combatant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spell {
    // ? Necessary?
    pub id: SpellID,
    pub target_type: TargetType,
    pub spell_type: SpellType,
}

pub trait SpellTrait {
    fn id(&self) -> &SpellID;
    fn cast(&self, caster: &mut Combatant);
}

pub type SpellID = String; // ? Maybe use int

pub const SPELL_TYPE_COUNT: usize = 13;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[repr(usize)]
pub enum DamageType {
    // ? Maybe make it scalable, not Aleph-Dependent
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
    // ? Maybe should be in front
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
