use aleph_core::ids::{CombatantId, VitalId};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum VitalError {
    #[error("Vital with ID {0} not found")]
    VitalNotFound(VitalId),
    #[error("Combatant with ID {0:?} not found")]
    CombatantNotFound(CombatantId),
    #[error("Value exceeded the vital's capacity")]
    ExceededMaxCapacity,
    #[error("Value must be finite and not negative")]
    InvalidValue,
}
