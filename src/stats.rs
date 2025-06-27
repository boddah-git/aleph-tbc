use log::trace;
use num_traits::NumCast;
use serde::{Deserialize, Serialize};

use crate::spell::SPELL_TYPE_COUNT;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CombatStats {
    pub max_hp: EffectiveValue<i32>,        // Max HP
    pub max_sp: EffectiveValue<i32>,        // Max SP
    pub max_poise: EffectiveValue<f32>,     // Max Poise/Parry Health
    pub load: EffectiveValue<f32>,          // Max Item Load
    pub skill_slots: EffectiveValue<u8>,    // Max Skill Slots
    pub cast_speed: EffectiveValue<i32>,    // Turn Order Priority

    pub proficiency: TypeModifierArray,     // Damage Dealt Multiplier
    pub vs: TypeModifierArray,              // Damage Received Divider
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct EffectiveValue<T>
where
    T: Copy + NumCast + std::ops::Add<Output = T>,
{
    pub base_value: T,                      // Value unaltered throughout combat
    pub adder: T,                           // Absolute value
    pub multiplier: f32,                    // Multiplicative value
}

impl<T> EffectiveValue<T>
where
    T: Copy + Default + NumCast + std::ops::Add<Output = T>,
{
    /// Returns `(B + A) * M` of this [`EffectiveValue<T>`].
    pub fn calculate(&self) -> T {
        trace!("Calculating");

        let sum = self.base_value + self.adder;
        let as_f32 = sum.to_f32().unwrap_or_default(); // Cast T -> f32
        let scaled = as_f32 * self.multiplier;
        NumCast::from(scaled).unwrap_or_default() // Cast back to T
    }
}

pub type TypeModifierArray = [EffectiveValue<f32>; SPELL_TYPE_COUNT];
