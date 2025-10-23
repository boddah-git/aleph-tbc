use serde::{Deserialize, Serialize};

use crate::identifiers::{CombatantId, EffectId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnEffectData {
    pub status: EffectStatus,
    pub effect_id: EffectId,
    pub target_id: CombatantId,
    pub source_id: Option<CombatantId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EffectStatus {
    ADDED,
    REMOVED,
    TRIGGERED,
}
