use std::{
    error::Error,
    fmt::{Display, Formatter},
};

use model::{
    combatant::CombatantId,
    effect::{effect::EffectId, instance::EffectInstanceId},
};

#[derive(Debug)]
pub enum EffectError {
    EffectNotFound(EffectId),
    CombatantNotFound(CombatantId),
    InstanceNotFound(EffectInstanceId),
}

impl Display for EffectError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            EffectError::EffectNotFound(id) => write!(f, "Effect with ID {} not found", id),
            EffectError::CombatantNotFound(id) => write!(f, "Combatant with ID {} not found", id),
            EffectError::InstanceNotFound(id) => {
                write!(f, "Effect Instance with ID {} not found", id)
            }
        }
    }
}

impl Error for EffectError {}
pub type EffectResult<T> = Result<T, EffectError>;
