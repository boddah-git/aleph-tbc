use std::{error::Error, fmt};

#[derive(Debug)]
pub enum ResourceError {
    DeadTargetError,
    DeadCasterError,
    ReviveAliveCombatantError,
}

impl fmt::Display for ResourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResourceError::DeadCasterError => {
                write!(f, "Error: Caster must be alive")
            }
            ResourceError::DeadTargetError => {
                write!(f, "Error: Target must be alive")
            }
            ResourceError::ReviveAliveCombatantError => {
                write!(f, "Error: Cannot revive an already alive combatant")
            }
        }
    }
}

impl Error for ResourceError {}
pub type ResourceResult<T> = Result<T, ResourceError>;
