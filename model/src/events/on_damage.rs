use serde::{Deserialize, Serialize};

use crate::{
    combat_stats::HP, enums::event_type::Event, events::event_list_builder::EventListBuilder,
    identifiers::CombatantId,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DamageDealtData {
    pub caster_id: CombatantId,
    pub target_id: u32,
    pub value: HP,
}

impl EventListBuilder {
    pub fn on_damage_dealt(
        self,
        caster_id: &CombatantId,
        target_id: &CombatantId,
        value: &HP,
    ) -> Self {
        self.add(Event::OnDamageDealt(DamageDealtData {
            caster_id: (caster_id.clone()),
            target_id: (target_id.clone()),
            value: (value.clone()),
        }))
    }
}
