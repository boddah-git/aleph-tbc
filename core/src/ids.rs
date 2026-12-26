use std::collections::HashSet;

use slotmap::new_key_type;

new_key_type! {
    pub struct CombatantId;
}

pub type DamageTypeId = u8;
pub type EffectId = u32;
pub type SpellId = u32;
pub type VitalId = u8;
pub type Turn = u32;

pub struct TurnSlot {
    pub actors: HashSet<CombatantId>, // 1..N combatants acting together
    pub turn_count: Turn,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum Caster {
    Combatant(CombatantId),
    Item,
    Terrain,
}

pub type Target = Caster;
