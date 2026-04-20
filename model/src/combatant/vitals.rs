use getset::{CopyGetters, Getters, Setters};
use serde::{Deserialize, Serialize};

use crate::combat_stats::{HP, Poise, SP};

#[derive(Debug, Clone, Copy, Getters, CopyGetters, Setters, Serialize, Deserialize)]
#[getset(get_copy = "pub")]
#[cfg_attr(feature = "mutable", getset(set = "pub"))]
pub struct Vitals {
    pub(crate) hp: HP,
    pub(crate) sp: SP,
    pub(crate) poise: Poise,
}

impl Vitals {
    pub(crate) fn new(hp: HP, sp: SP, poise: Poise) -> Self {
        Self { hp, sp, poise }
    }
}
