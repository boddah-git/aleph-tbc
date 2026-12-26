use aleph_core::ids::CombatantId;
use thiserror::Error;

use crate::model::modifier::ModifierId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum StatError {
    #[error("Combatant with ID {0:?} not found")]
    CombatantNotFound(CombatantId),
    #[error("Modifier with ID {0} not found")]
    ModifierNotFound(ModifierId),
    #[error("Maximum stacks reached: {0}")]
    MaxStacksReached(usize),
    #[error("Modifier {0} is already present")]
    ModifierAlreadyPresent(ModifierId),
    #[error("No stats were given for the modifier")]
    NoStatsForModifier,
    #[error("Stat not found in the combatant's storage")]
    StatNotFound,
    #[error("Modifier value must be finite")]
    InvalidValue,
}
