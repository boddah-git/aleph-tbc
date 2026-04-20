use getset::{CopyGetters, Getters};
use serde::{Deserialize, Serialize};

use crate::{combatant::CombatantId, effect::effect::EffectId};

pub type EffectInstanceId = u64;

#[derive(Debug, Clone, Serialize, Deserialize, Getters, CopyGetters)]
#[getset(get_copy = "pub")]
pub struct EffectInstance {
    instance_id: EffectInstanceId,
    effect_id: EffectId,
    source_id: Option<CombatantId>,
    turns_elapsed: u8,
    stacks: u8,
}

impl EffectInstance {
    pub fn new(
        instance_id: EffectInstanceId,
        effect_id: EffectId,
        source_id: Option<CombatantId>,
    ) -> Self {
        Self {
            instance_id,
            effect_id,
            source_id,
            turns_elapsed: 0,
            stacks: 1,
        }
    }
}
