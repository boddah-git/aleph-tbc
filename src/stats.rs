use log::trace;
use num_traits::NumCast;
use serde::{Deserialize, Serialize};

use crate::spell::SPELL_TYPE_COUNT;

pub type HP = u32;
pub type SP = u32;
pub type Poise = f32;
pub type Load = f32;
pub type SkillSlots = u8;
pub type CastSpeed = u32;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CombatStats {
    pub max_hp: EffectiveValue<HP>,              // Max HP
    pub max_sp: EffectiveValue<SP>,              // Max SP
    pub max_poise: EffectiveValue<Poise>,        // Max Poise/Parry Health
    pub load: EffectiveValue<Load>,              // Max Item Load
    pub skill_slots: EffectiveValue<SkillSlots>, // Max Skill Slots
    pub cast_speed: EffectiveValue<CastSpeed>,   // Turn Order Priority

    pub proficiency: TypeModifierArray, // Damage Dealt Multiplier
    pub vs: TypeModifierArray,          // Damage Received Divider
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct EffectiveValue<T>
where
    T: Copy + NumCast + std::ops::Add<Output = T>,
{
    pub base_value: T,   // Value unaltered throughout combat
    pub adder: T,        // Absolute value
    pub multiplier: f32, // Multiplicative value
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
