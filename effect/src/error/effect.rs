use aleph_core::ids::{CombatantId, EffectId};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EffectError {
    #[error("Effect with ID {0} not found")]
    EffectNotFound(EffectId),
    #[error("Combatant with ID {0:?} not found")]
    CombatantNotFound(CombatantId),
    #[error("This effect is tracked per caster, but no caster was given")]
    MissingCaster,
}
