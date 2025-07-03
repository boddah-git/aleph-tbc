use anyhow::{Ok, anyhow};
use std::collections::HashMap;

use crate::{
    effect::{EffectID, EffectTrait, EventTriggerType},
    spell::{SpellID, SpellTrait},
};

pub struct CombatRegistry {
    native_spells: HashMap<SpellID, Box<dyn SpellTrait>>,
    native_effects: HashMap<EffectID, Box<dyn EffectTrait>>, // TODO Add Modded Spells/Effects
}

impl CombatRegistry {
    pub fn add_spell(&mut self, spell: Box<dyn SpellTrait>) {
        self.native_spells.insert(spell.id().to_string(), spell); // TODO Should insert into Modded Spell, native_spell should be read_only
    }

    pub fn add_effect(&mut self, effect: Box<dyn EffectTrait>) {
        self.native_effects.insert(effect.id().to_string(), effect); // TODO Should insert into Modded Effets, native_effect should be read_only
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
            return Err(anyhow!("No spell found with id {}", effect_id)); // TODO Should check if exists in Modded Effects
        }
    }
}

pub fn get_registry() -> CombatRegistry {
    todo!()
}
