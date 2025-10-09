use serde::{Deserialize, Serialize};

/// Number of damage/spell types in the system
pub const DAMAGE_TYPE_COUNT: usize = 13;

/// Different types of damage that can be dealt
#[derive(Copy, Debug, Clone, Serialize, Deserialize)]
#[repr(usize)]
pub enum DamageType {
    Slash = 0,
    Pierce,
    Blunt,
    Thaumaturgy,
    Theurgy,
    Goetia,
    Support,
    Poison,
    Bleed,
    Burn,
    Frost,
    Zahir,
    Sleep,
}

/// Value object representing damage data for calculations
#[derive(Copy, Clone, Debug)]
pub struct DamageData {
    pub damage_type: Option<DamageType>,
    pub base_value: f32,
    pub can_crit: bool,
}

impl DamageData {
    /// Creates new damage data
    pub fn new(damage_type: Option<DamageType>, base_value: f32) -> Self {
        Self {
            damage_type,
            base_value,
            can_crit: false,
        }
    }

    pub fn crittable(damage_type: Option<DamageType>, base_value: f32) -> Self {
        Self {
            damage_type,
            base_value,
            can_crit: true,
        }
    }

    /// Creates typed damage data
    pub fn typed(damage_type: DamageType, base_value: f32) -> Self {
        Self::new(Some(damage_type), base_value)
    }

    /// Creates pure damage (no type)
    pub fn pure(base_value: f32) -> Self {
        Self::new(None, base_value)
    }
}
