use getset::CopyGetters;

#[derive(Debug, Clone, Copy, CopyGetters)]
#[get_copy = "pub"]
pub struct Crit {
    chance: f64,
    multiplier: f64,
}

impl Crit {
    pub fn new(chance: f64, multiplier: f64) -> Self {
        Self { chance, multiplier }
    }
}
