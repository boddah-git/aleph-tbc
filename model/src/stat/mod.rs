use crate::stat::modifier::{Modifier, ModifierId};
use getset::{CopyGetters, Getters};
use serde::{Deserialize, Serialize};
use std::{cell::Cell, collections::HashMap};

pub mod getters;
pub mod modifier;
pub mod operation;
#[cfg(feature = "mutable")]
pub mod setters;

pub type StatId = usize;
pub const MAX_STATS: usize = 16;

#[derive(Debug, Clone, Serialize, Deserialize, Getters, CopyGetters)]
pub struct Stat {
    #[get_copy = "pub"]
    pub(crate) base: f64,
    pub(crate) sum: f64,
    pub(crate) product: f64,
    pub(crate) nullified_count: usize,
    #[get_copy = "pub"]
    pub(crate) min_value: Option<f64>,
    #[get_copy = "pub"]
    pub(crate) max_value: Option<f64>,
    pub(crate) cached_value: Cell<f64>,
    pub(crate) dirty: Cell<bool>,
    #[get = "pub"]
    pub(crate) modifiers: HashMap<ModifierId, Modifier>,
}

impl Stat {
    pub fn new(base: f64) -> Self {
        Self {
            base,
            sum: 0.0,
            product: 1.0,
            nullified_count: 0,
            cached_value: Cell::new(base),
            dirty: Cell::new(false),
            modifiers: HashMap::new(),
            min_value: Some(0.0),
            max_value: None,
        }
    }

    /// Pass `None` to either bound to preserve the `new` default (min=0, max=unbounded).
    pub fn with_bounds(base: f64, min: Option<f64>, max: Option<f64>) -> Self {
        let mut stat = Self::new(base);
        stat.min_value = min;
        stat.max_value = max;
        stat.dirty.set(true);
        stat
    }
}

pub trait ToStat {
    fn to_stat(&self) -> Stat;
}

impl ToStat for f64 {
    fn to_stat(&self) -> Stat {
        Stat::new(*self)
    }
}

impl ToStat for u32 {
    fn to_stat(&self) -> Stat {
        Stat::new(*self as f64)
    }
}