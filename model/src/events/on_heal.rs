use serde::{Deserialize, Serialize};

use crate::{
    combat_stats::HP, enums::event_type::Event, events::event_list_builder::EventListBuilder,
    identifiers::CombatantId,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealData {
    pub healer_id: CombatantId,
    pub target_id: CombatantId,
    pub value: HP,
}

impl EventListBuilder {
    pub fn on_heal(self, healer_id: &CombatantId, target_id: &CombatantId, value: &HP) -> Self {
        self.add(Event::OnHeal(HealData {
            healer_id: healer_id.clone(),
            target_id: target_id.clone(),
            value: value.clone(),
        }))
    }
}
