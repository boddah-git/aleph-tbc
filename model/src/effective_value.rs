use log::trace;
use num_traits::NumCast;
use serde::{Deserialize, Serialize};

/// Value object that represents a stat with base value, modifiers, and multipliers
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
    /// Creates a new EffectiveValue with only a base value
    pub fn new(base_value: T) -> Self {
        Self {
            base_value,
            adder: T::default(),
            multiplier: 1.0,
        }
    }

    /// Returns `(B + A) * M` of this [`EffectiveValue<T>`].
    pub fn calculate(&self) -> T {
        trace!("Calculating");

        let sum = self.base_value + self.adder;
        let as_f32 = sum.to_f32().unwrap_or_default(); // Cast T -> f32
        let scaled = as_f32 * self.multiplier;
        NumCast::from(scaled).unwrap_or_default() // Cast back to T
    }

    /// Adds to the adder component
    pub fn add_modifier(&mut self, value: T) {
        self.adder = self.adder + value;
    }

    /// Applies a multiplicative modifier
    pub fn apply_multiplier(&mut self, multiplier: f32) {
        self.multiplier *= multiplier;
    }
}
