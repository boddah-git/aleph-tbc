use serde::{Deserialize, Serialize};

/// Number of damage/spell types in the system
pub const DAMAGE_TYPE_COUNT: usize = 13;

const DEFAULT_VARIANCE: f64 = 0.0;

/// Different types of damage that can be dealt
#[derive(Copy, Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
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
    pub base_value: f64,
    pub can_crit: bool,
    pub is_piercing: bool,
    pub variance: f64,
}

impl DamageData {
    /// Creates new damage data
    pub fn new(
        damage_type: Option<DamageType>,
        base_value: f64,
        can_crit: bool,
        is_piercing: bool,
        variance: f64,
    ) -> Self {
        Self {
            damage_type,
            base_value,
            can_crit,
            is_piercing,
            variance,
        }
    }

    pub fn typed(damage_type: DamageType, base_value: f64) -> Self {
        Self {
            damage_type: Some(damage_type),
            base_value,
            can_crit: false,
            is_piercing: false,
            variance: DEFAULT_VARIANCE,
        }
    }

    pub fn pure(base_value: f64) -> Self {
        Self {
            damage_type: None,
            base_value,
            can_crit: false,
            is_piercing: true,
            variance: DEFAULT_VARIANCE,
        }
    }

    pub fn with_variance(mut self, variance: f64) -> Self {
        self.variance = variance;
        self
    }

    pub fn piercing(mut self) -> Self {
        self.is_piercing = true;
        self
    }

    pub fn crittable(mut self) -> Self {
        self.can_crit = true;
        self
    }
}
