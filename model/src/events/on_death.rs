use serde::{Deserialize, Serialize};

use crate::{
    enums::event_type::Event, events::event_list_builder::EventListBuilder,
    identifiers::CombatantId,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeathData {
    pub combatant_id: CombatantId,
}

impl EventListBuilder {
    pub fn on_death(self, combatant_id: &CombatantId) -> Self {
        self.add(Event::OnDeath(DeathData {
            combatant_id: combatant_id.clone(),
        }))
    }
}
