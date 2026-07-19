use std::{
    error::Error,
    fmt::{Display, Formatter},
};

use model::{combatant::CombatantId, stat::modifier::ModifierId};

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub enum StatError {
    CombatantNotFound(CombatantId),
    ModifierNotFound(ModifierId),
    MaxStacksReached { current: usize },
    ModifierAlreadyPresent(ModifierId),
    NoStatsForModifier()
}

impl Display for StatError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            StatError::ModifierNotFound(id) => write!(f, "Modifier with ID {} not found", id),
            StatError::MaxStacksReached { current} => {
                write!(f, "Maximum stacks reached: {}", current)
            }
            StatError::ModifierAlreadyPresent(id) => {
                write!(f, "Modifier {} is already present", id)
            },
            StatError::NoStatsForModifier() => {
                write!(f, "There are no StatTypes for modification")
            },
            StatError::CombatantNotFound(id) => { 
                write!(f, "Combatant with ID {} not found", id) 
            },
        }
    }
}

impl Error for StatError {}
pub type StatResult<T> = Result<T, StatError>;
