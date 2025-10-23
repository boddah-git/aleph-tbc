use serde::{Deserialize, Serialize};

use crate::{
    enums::event_type::Event, events::event_list_builder::EventListBuilder,
    identifiers::CombatantId,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParryData {
    pub defender_id: CombatantId,
    pub attacker_id: CombatantId,
}

impl EventListBuilder {
    pub fn on_parry_succeded(self, defender_id: &CombatantId, attacker_id: &CombatantId) -> Self {
        self.add(Event::OnParrySucceded(ParryData {
            defender_id: defender_id.clone(),
            attacker_id: attacker_id.clone(),
        }))
    }

    pub fn on_parry_failed(self, defender_id: &CombatantId, attacker_id: &CombatantId) -> Self {
        self.add(Event::OnParryFailed(ParryData {
            defender_id: defender_id.clone(),
            attacker_id: attacker_id.clone(),
        }))
    }
}
