use serde::{Deserialize, Serialize};

use crate::{
    combatant::CombatantId, effect::effect::EffectId, enums::event_type::Event,
    events::event_list_builder::EventListBuilder,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectData {
    pub effect_id: EffectId,
    pub target_id: CombatantId,
    pub source_id: Option<CombatantId>,
}

impl EventListBuilder {
    pub fn on_effect_added(
        self,
        effect_id: EffectId,
        target_id: CombatantId,
        source_id: Option<CombatantId>,
    ) -> Self {
        self.add(Event::OnEffectAdded(EffectData {
            effect_id: effect_id,
            target_id: target_id,
            source_id: source_id,
        }))
    }

    pub fn on_effect_removed(
        self,
        effect_id: &EffectId,
        target_id: &CombatantId,
        source_id: &Option<CombatantId>,
    ) -> Self {
        self.add(Event::OnEffectRemoved(EffectData {
            effect_id: effect_id.clone(),
            target_id: target_id.clone(),
            source_id: source_id.clone(),
        }))
    }
}
