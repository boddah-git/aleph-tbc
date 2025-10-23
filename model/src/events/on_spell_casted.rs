use serde::{Deserialize, Serialize};

use crate::{
    enums::event_type::Event,
    events::event_list_builder::EventListBuilder,
    identifiers::{CombatantId, SpellId},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellCastedData {
    pub spell_id: SpellId,
    pub caster_id: CombatantId,
    pub target_id: CombatantId,
}

impl EventListBuilder {
    pub fn on_spell_casted(
        self,
        spell_id: &SpellId,
        caster_id: &CombatantId,
        target_id: &CombatantId,
    ) -> Self {
        self.add(Event::OnSpellCasted(SpellCastedData {
            spell_id: spell_id.clone(),
            caster_id: caster_id.clone(),
            target_id: target_id.clone(),
        }))
    }
}
