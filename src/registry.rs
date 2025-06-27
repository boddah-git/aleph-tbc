use std::collections::HashMap;

use crate::{
    effect::EffectTrait,
    spell::{SpellID, SpellTrait},
};

pub struct CombatRegistry {
    native_spells: HashMap<SpellID, Box<dyn SpellTrait>>,
    native_effects: HashMap<SpellID, Box<dyn EffectTrait>>,
}
