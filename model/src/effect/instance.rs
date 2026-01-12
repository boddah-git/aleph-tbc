use serde::{Deserialize, Serialize};

use crate::{combatant::CombatantId, effect::effect::EffectId};

pub type EffectInstanceId = u64;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectInstance {
    pub instance_id: EffectInstanceId,
    pub effect_id: EffectId,
    pub source_id: Option<CombatantId>,
    pub turns_elapsed: u8,
    pub stacks: u8,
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

impl EffectInstance {
    pub fn instance_id(&self) -> EffectInstanceId {
        self.instance_id
    }

    pub fn effect_id(&self) -> EffectId {
        self.effect_id
    }

    pub fn caster_id(&self) -> Option<CombatantId> {
        self.source_id
    }

    pub fn turns_elapsed(&self) -> u8 {
        self.turns_elapsed
    }

    pub fn stacks(&self) -> u8 {
        self.stacks
    }
}
