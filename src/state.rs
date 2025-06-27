use std::collections::HashMap;

use crate::combatant::{Combatant, CombatantID};

pub struct CombatState {
    pub combatants: HashMap<CombatantID, Combatant>,
    pub allies: Vec<CombatantID>,
    pub enemies: Vec<CombatantID>,

    pub turn: u32,
    pub turn_idx: u32,
    pub turn_order: Vec<CombatantID>,
}
