use core::ids::EffectId;
use std::{
    error::Error,
    fmt::{Display, Formatter},
};

#[derive(Debug)]
pub enum EffectRegistryError {
    EffectNotFound(EffectId),
    EffectAlreadyRegistered(EffectId),
}

impl Display for EffectRegistryError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            EffectRegistryError::EffectNotFound(id) => write!(f, "Effect with ID {} not found", id),
            EffectRegistryError::EffectAlreadyRegistered(id) => {
                write!(f, "Effect with ID {} was already registered", id)
            }
        }
    }
}

impl Error for EffectRegistryError {}
