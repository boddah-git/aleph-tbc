use getset::CopyGetters;

const DEFAULT_VARIANCE: f64 = 0.0;
pub const MAX_DAMAGE_TYPES: u8 = u8::MAX;

pub mod crit;
pub mod data;

#[derive(Debug, Clone, Copy, CopyGetters)]
#[get_copy = "pub"]
pub struct DamageResult {
    damage_dealt: f64,
    is_crit: bool,
    variance: f64,
}

impl DamageResult {
    pub fn new(damage_dealt: f64, is_crit: bool, variance: f64) -> Self {
        Self {
            damage_dealt,
            is_crit,
            variance,
        }
    }
}
