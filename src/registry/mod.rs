use anyhow::{Ok, anyhow};
use once_cell::sync::Lazy;
use std::collections::HashMap;

use crate::{
    effect::{Effect, EffectData, EffectID, EventTriggerType},
    registry::effects::register_native_effects,
    spell::{Spell, SpellID},
};

mod effects;
mod spells;

pub struct CombatRegistry {
    spells: HashMap<SpellID, Spell>,
    effects: HashMap<EffectID, Effect>,
}

impl CombatRegistry {
    pub fn handle_event_for_effect(
        &self,
        effect_id: &EffectID,
        event: &EventTriggerType,
        data: &EffectData,
    ) -> anyhow::Result<()> {
        if let Some(effect) = self.effects.get(effect_id) {
            if let Some(handler) = effect.events.get(event) {
                handler(data)
            } else {
                Err(anyhow!(
                    "Effect '{}' does not handle event '{:?}'",
                    effect_id,
                    event
                ))
            }
        } else {
            Err(anyhow!("No effect found with id '{}'", effect_id))
        }
    }

    pub fn get_effect_events(&self, effect_id: &EffectID) -> anyhow::Result<Vec<EventTriggerType>> {
        if let Some(effect) = self.effects.get(effect_id) {
            let events = effect
                .events
                .keys()
                .cloned()
                .collect::<Vec<EventTriggerType>>();

            Ok(events)
        } else {
            Err(anyhow!("No effect found with id '{}'", effect_id))
        }
    }
}

pub static NATIVE_REGISTRY: Lazy<CombatRegistry> = Lazy::new(|| CombatRegistry {
    spells: spells::register_native_spells(),
    effects: register_native_effects(),
});
