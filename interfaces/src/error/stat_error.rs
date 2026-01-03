use std::{
    error::Error,
    fmt::{Display, Formatter},
};

use model::stat::modifier::ModifierId;

#[derive(Debug, Clone, PartialEq)]
pub enum StatError {
    ModifierNotFound(ModifierId),
    MaxStacksReached { current: usize, max: usize },
    InvalidStackCount(usize),
    NotStackable(ModifierId),
    InvalidBounds { min: f64, max: f64 },
}

impl Display for StatError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            StatError::ModifierNotFound(id) => write!(f, "Modifier with ID {} not found", id),
            StatError::MaxStacksReached { current, max } => {
                write!(f, "Maximum stacks reached: {}/{}", current, max)
            }
            StatError::InvalidStackCount(count) => {
                write!(f, "Invalid stack count: {}", count)
            }
            StatError::NotStackable(id) => {
                write!(f, "Modifier {} is not stackable", id)
            }
            StatError::InvalidBounds { min, max } => {
                write!(
                    f,
                    "Invalid bounds: min ({}) must be less than max ({})",
                    min, max
                )
            }
        }
    }
}

impl Error for StatError {}
pub type StatResult<T> = Result<T, StatError>;
