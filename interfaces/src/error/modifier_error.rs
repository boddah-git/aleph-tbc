use std::{
    error::Error,
    fmt::{Display, Formatter},
};

use model::stat::modifier::ModifierId;

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub enum ModifierError {
    ModifierNotFound(ModifierId),
    MaxStacksReached { current: usize },
    ModifierAlreadyPresent(ModifierId),
    NoStatsForModifier()
}

impl Display for ModifierError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ModifierError::ModifierNotFound(id) => write!(f, "Modifier with ID {} not found", id),
            ModifierError::MaxStacksReached { current} => {
                write!(f, "Maximum stacks reached: {}", current)
            }
            ModifierError::ModifierAlreadyPresent(id) => {
                write!(f, "Modifier {} is already present", id)
            },
            ModifierError::NoStatsForModifier() => {
                write!(f, "There are no StatTypes for modification")
            },
                    }
    }
}

impl Error for ModifierError {}
pub type ModifierResult<T> = Result<T, ModifierError>;
