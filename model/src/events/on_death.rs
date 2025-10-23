use serde::{Deserialize, Serialize};

use crate::identifiers::CombatantId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnDeathData {
    pub combatant_id: CombatantId,
}
