use aleph_core::ids::EffectId;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EffectRegistryError {
    #[error("Effect with ID {0} not found")]
    EffectNotFound(EffectId),
    #[error("Effect with ID {0} was already registered")]
    EffectAlreadyRegistered(EffectId),
}
