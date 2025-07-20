use anyhow::{Ok, anyhow};
use std::collections::HashMap;

use crate::{
    effect::{Effect, EffectData, EffectID, EffectTrait, EventTriggerType},
    spell::{SpellID, SpellTrait},
};

pub struct CombatRegistry {
    native_spells: HashMap<SpellID, Box<dyn SpellTrait>>,
    native_effects: HashMap<EffectID, Effect>,
    // TODO Add Modded Spells/Effects
}

impl CombatRegistry {
    pub fn add_spell(&mut self, spell: Box<dyn SpellTrait>) {
        self.native_spells.insert(spell.id().to_string(), spell); // TODO Should insert into Modded Spell, native_spell should be read_only
    }

    pub fn add_effect(&mut self, effect: Effect) {
        self.native_effects.insert(effect.id.to_string(), effect); // TODO Should insert into Modded Effets, native_effect should be read_only
    }

    pub fn handle_event_for_effect(
        &self,
        effect_id: EffectID,
        event: EventTriggerType,
        data: EffectData,
    ) -> anyhow::Result<()> {
        if let Some(effect) = self.native_effects.get(&effect_id) {
            if let Some(handler) = effect.events.get(&event) {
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
}

pub fn get_registry() -> CombatRegistry {
    todo!()
}
