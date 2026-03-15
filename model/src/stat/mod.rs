use std::{cell::Cell, collections::HashMap};

use serde::{Deserialize, Serialize};

use crate::stat::modifier::{Modifier, ModifierId};

pub mod getters;
pub mod modifier;
#[cfg(feature = "mutable")]
pub mod setters;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stat {
    base: f64,

    sum: f64,
    product: f64,

    nullified_count: usize,

    min_value: Option<f64>,
    max_value: Option<f64>,

    cached_value: Cell<f64>,
    dirty: Cell<bool>,

    modifiers: HashMap<ModifierId, Modifier>,
}

impl Stat {
    /// Creates a new [`Stat`] with min_value 0.
    pub fn new(base: f64) -> Self {
        Self {
            base,
            sum: 0.0,
            nullified_count: 0,
            product: 1.0,
            cached_value: Cell::new(base),
            dirty: Cell::new(false),
            modifiers: HashMap::new(),
            min_value: Some(0.0),
            max_value: None,
        }
    }

    /// Creates a new [`Stat`] with minimum and maximum bounds.
    pub fn with_bounds(base: f64, min: f64, max: f64) -> Self {
        let mut stat = Self::new(base);
        stat.min_value = Some(min);
        stat.max_value = Some(max);
        stat.dirty.set(true);
        stat
    }

    /// Creates a new [`Stat`] with minimum bounds.
    pub fn with_min(base: f64, min: f64) -> Self {
        let mut stat = Self::new(base);
        stat.min_value = Some(min);
        stat.dirty.set(true);
        stat
    }

    /// Creates a new [`Stat`] with maximum bounds.
    pub fn with_max(base: f64, max: f64) -> Self {
        let mut stat = Self::new(base);
        stat.max_value = Some(max);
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
