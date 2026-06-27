use std::{
    error::Error,
    fmt::{Display, Formatter},
};

use model::stat::modifier::ModifierId;

#[derive(Debug, Clone, PartialEq)]
pub enum ModifierError {
    ModifierNotFound(ModifierId),
    MaxStacksReached { current: usize, max: usize },
    InvalidStackCount(usize),
    NotStackable(ModifierId),
    InvalidBounds { min: f64, max: f64 },
}

impl Display for ModifierError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ModifierError::ModifierNotFound(id) => write!(f, "Modifier with ID {} not found", id),
            ModifierError::MaxStacksReached { current, max } => {
                write!(f, "Maximum stacks reached: {}/{}", current, max)
            }
            ModifierError::InvalidStackCount(count) => {
                write!(f, "Invalid stack count: {}", count)
            }
            ModifierError::NotStackable(id) => {
                write!(f, "Modifier {} is not stackable", id)
            }
            ModifierError::InvalidBounds { min, max } => {
                write!(
                    f,
                    "Invalid bounds: min ({}) must be less than max ({})",
                    min, max
                )
            }
        }
    }
}

impl Error for ModifierError {}
pub type ModifierResult<T> = Result<T, ModifierError>;
