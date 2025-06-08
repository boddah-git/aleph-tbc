use num_traits::NumCast;
use serde::{Deserialize, Serialize};

use crate::spell::SPELL_TYPE_COUNT;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CombatStats {
    pub max_hp: EffectiveValue<i32>,
    pub max_sp: EffectiveValue<i32>,
    pub max_poise: EffectiveValue<f32>,
    pub load: EffectiveValue<f32>,
    pub skill_slots: EffectiveValue<u8>,
    pub cast_speed: EffectiveValue<i32>,

    pub proficiency: TypeModifierArray,
    pub vs: TypeModifierArray,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct EffectiveValue<T>
where
    T: Copy + NumCast + std::ops::Add<Output = T>,
{
    pub base_value: T,
    pub adder: T,
    pub multiplier: f32,
}

impl<T> EffectiveValue<T>
where
    T: Copy + Default + NumCast + std::ops::Add<Output = T>,
{
    pub fn calculate(&self) -> T {
        let sum = self.base_value + self.adder;
        let as_f32 = sum.to_f32().unwrap_or_default(); // Cast T -> f32
        let scaled = as_f32 * self.multiplier;
        NumCast::from(scaled).unwrap_or_default() // Cast back to T
    }
}

pub type TypeModifierArray = [EffectiveValue<f32>; SPELL_TYPE_COUNT];
