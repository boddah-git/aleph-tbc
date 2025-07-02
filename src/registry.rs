use std::collections::HashMap;

use crate::{
    effect::{EffectID, EffectTrait},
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
}
