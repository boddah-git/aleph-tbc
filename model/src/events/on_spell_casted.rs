use serde::{Deserialize, Serialize};

use crate::identifiers::{CombatantId, SpellId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnSpellCastedData {
    pub spell_id: SpellId,
    pub caster_id: CombatantId,
    pub target_id: CombatantId,
}
