use std::{
    error::Error,
    fmt::{Display, Formatter},
};

use model::effect::{EffectId, instance::EffectInstanceId};

#[derive(Debug)]
pub enum EffectError {
    EffectNotFound(EffectId),
    InstanceNotFound(EffectInstanceId),
}

impl Display for EffectError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            EffectError::EffectNotFound(id) => write!(f, "Effect with ID {} not found", id),
            EffectError::InstanceNotFound(id) => {
                return write!(f, "Effect Instance with ID {} not found", id);
            }
        }
    }
}

impl Error for EffectError {}
pub type EffectResult<T> = Result<T, EffectError>;
