use serde::{Deserialize, Serialize};

use crate::{combat_stats::HP, identifiers::CombatantId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnHealData {
    pub healer_id: CombatantId,
    pub target_id: CombatantId,
    pub value: HP,
}
