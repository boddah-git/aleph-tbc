use serde::{Deserialize, Serialize};

use crate::identifiers::CombatantId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnParryData {
    pub result: ParryResult,
    pub defender_id: CombatantId,
    pub attacker_id: CombatantId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ParryResult {
    FAILED,
    SUCCEEDED,
}
