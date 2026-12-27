use aleph_core::ids::CombatantId;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum TurnError {
    #[error("No combatants in queue")]
    NoCombatants,
    #[error("CombatantNotFound")]
    CombatantNotFound(CombatantId),
}
