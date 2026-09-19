use crate::{
    damage::{DEFAULT_VARIANCE, crit::Crit},
    ids::DamageTypeId,
};

/// Value object representing damage data for calculations
#[derive(Copy, Clone, Debug)]
pub struct DamageData {
    pub damage_type: Option<DamageTypeId>,
    pub base_value: f64,
    pub crit: Option<Crit>,
    pub is_piercing: bool,
    pub variance: f64,
}

impl DamageData {
    /// Creates new damage data
    pub fn new(
        damage_type: Option<DamageTypeId>,
        base_value: f64,
        crit: Option<Crit>,
        is_piercing: bool,
        variance: f64,
    ) -> Self {
        Self {
            damage_type,
            base_value,
            crit,
            is_piercing,
            variance,
        }
    }

    pub fn typed(damage_type: DamageTypeId, base_value: f64) -> Self {
        Self {
            damage_type: Some(damage_type),
            base_value,
            crit: None,
            is_piercing: false,
            variance: DEFAULT_VARIANCE,
        }
    }

    pub fn pure(base_value: f64) -> Self {
        Self {
            damage_type: None,
            base_value,
            crit: None,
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

    pub fn crittable(mut self, chance: f64, multiplier: f64) -> Self {
        self.crit = Some(Crit::new(chance, multiplier));
        self
    }
}
