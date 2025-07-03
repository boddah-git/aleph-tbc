use anyhow::{Ok, anyhow};
use std::collections::HashMap;

use crate::{
    effect::{EffectID, EffectTrait, EventTriggerType},
    spell::{SpellID, SpellTrait},
};

pub struct CombatRegistry {
    native_spells: HashMap<SpellID, Box<dyn SpellTrait>>,
    native_effects: HashMap<EffectID, Box<dyn EffectTrait>>,
}

impl CombatRegistry {
    pub fn add_spell(&mut self, spell: Box<dyn SpellTrait>) {
        self.native_spells.insert(spell.id().to_string(), spell);
    }

    pub fn add_effect(&mut self, effect: Box<dyn EffectTrait>) {
        self.native_effects.insert(effect.id().to_string(), effect);
    }

    pub fn get_spell(&self, spell_id: SpellID) -> anyhow::Result<Box<dyn SpellTrait>> {
        if let Some(spell) = self.native_spells.get(&spell_id) {
            todo!()
        } else {
            return Err(anyhow!("No spell found with id {}", spell_id));
        }
    }

    pub fn handle_event_for_effect(
        &self,
        effect_id: EffectID,
        event: EventTriggerType,
    ) -> anyhow::Result<()> {
        if let Some(effect_box) = self.native_effects.get(&effect_id) {
            effect_box.as_ref().handle_event(event);
            Ok(())
        } else {
            return Err(anyhow!("No spell found with id {}", effect_id));
        }
    }
}

pub fn get_registry() -> CombatRegistry {
    todo!()
}
