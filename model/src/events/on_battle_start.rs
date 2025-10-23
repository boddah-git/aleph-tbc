use serde::{Deserialize, Serialize};

use crate::identifiers::CombatantId;

// Battle flow event data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnBattleStartData {
    pub combatants: Vec<CombatantId>,
}
