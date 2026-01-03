use serde::{Deserialize, Serialize};

use crate::{
    combatant::CombatantId, enums::event_type::Event, events::event_list_builder::EventListBuilder,
    identifiers::Turn,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnData {
    pub turn_number: Turn,
    pub combatant_id: CombatantId,
}

impl EventListBuilder {
    pub fn on_turn_start(self, turn_number: &Turn, combatant_id: &CombatantId) -> Self {
        self.add(Event::OnTurnStart(TurnData {
            turn_number: turn_number.clone(),
            combatant_id: combatant_id.clone(),
        }))
    }

    pub fn on_turn_end(self, turn_number: &Turn, combatant_id: &CombatantId) -> Self {
        self.add(Event::OnTurnStart(TurnData {
            turn_number: turn_number.clone(),
            combatant_id: combatant_id.clone(),
        }))
    }
}
