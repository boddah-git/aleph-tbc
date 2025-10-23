use serde::{Deserialize, Serialize};

use crate::{combat_stats::HP, identifiers::CombatantId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnDamageDealtData {
    pub caster_id: CombatantId,
    pub target_id: u32,
    pub value: HP,
}
