use std::collections::HashSet;

use crate::combatant::CombatantId;

pub type Turn = u32;

pub struct TurnSlot {
    pub actors: HashSet<CombatantId>, // 1..N combatants acting together
    pub turn_count: Turn,
}
