use serde::{Deserialize, Serialize};

use crate::identifiers::{CombatantId, Turn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnTurnEndData {
    pub turn_number: Turn,
    pub combatant_id: CombatantId,
}
