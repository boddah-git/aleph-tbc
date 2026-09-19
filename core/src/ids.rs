use std::collections::HashSet;

pub type CombatantId = u32;
pub type DamageTypeId = u8;
pub type EffectId = u32;
pub type SpellId = u32;
pub type Turn = u32;

pub struct TurnSlot {
    pub actors: HashSet<CombatantId>, // 1..N combatants acting together
    pub turn_count: Turn,
}
