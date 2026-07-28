use std::{
    error::Error,
    fmt::{Display, Formatter},
};

use model::{combatant::CombatantId, effect::EffectId};

#[derive(Debug)]
pub enum EffectError {
    EffectNotFound(EffectId),
    CombatantNotFound(CombatantId),
    IncorrectAddition(),
}

impl Display for EffectError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            EffectError::EffectNotFound(id) => write!(f, "Effect with ID {} not found", id),
            EffectError::IncorrectAddition() => {
                write!(
                    f,
                    "Effect could not be added since it it's identity is defined by it's caster, but a caster wasn't defined"
                )
            }
            EffectError::CombatantNotFound(id) => write!(f, "Combatant with ID {} not found", id),
        }
    }
}

impl Error for EffectError {}
pub type EffectResult<T> = Result<T, EffectError>;
