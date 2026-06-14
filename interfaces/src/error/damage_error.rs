use std::{error::Error, fmt};

#[derive(Debug)]
pub enum DamageError {
    DeadTargetError,
    DeadCasterError,
    ReviveAliveCombatantError,
}

impl fmt::Display for DamageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DamageError::DeadCasterError => {
                write!(f, "Error: Caster must be alive")
            }
            DamageError::DeadTargetError => {
                write!(f, "Error: Target must be alive")
            }
            DamageError::ReviveAliveCombatantError => {
                write!(f, "Error: Cannot revive an already alive combatant")
            }
        }
    }
}

impl Error for DamageError {}
pub type ResourceResult<T> = Result<T, DamageError>;
