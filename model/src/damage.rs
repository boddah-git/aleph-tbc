pub type DamageTypeId = u16;

/// Number of damage/spell types in the system
pub const DAMAGE_TYPE_COUNT: usize = 13;

const DEFAULT_VARIANCE: f64 = 0.0;

/// Value object representing damage data for calculations
#[derive(Copy, Clone, Debug)]
pub struct DamageData {
    pub damage_type: Option<DamageTypeId>,
    pub base_value: f64,
    pub can_crit: bool,
    pub is_piercing: bool,
    pub variance: f64,
}

impl DamageData {
    /// Creates new damage data
    pub fn new(
        damage_type: Option<DamageTypeId>,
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

    pub fn typed(damage_type: DamageTypeId, base_value: f64) -> Self {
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
