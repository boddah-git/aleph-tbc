use aleph_core::ids::EffectId;

use crate::{error::registry::EffectRegistryError, model::Effect};

pub type EffectRegistryResult<T> = Result<T, EffectRegistryError>;

/// Holds the definition of every effect, keyed by id.
pub trait EffectRegistry {
    /// Adds a definition.
    ///
    /// # Errors
    ///
    /// `EffectAlreadyRegistered` if the id is taken.
    fn register(&mut self, effect: Effect) -> EffectRegistryResult<()>;
    /// Returns the definition of `effect`.
    ///
    /// # Errors
    ///
    /// `EffectNotFound` if it was never registered.
    fn get_data(&self, effect: EffectId) -> EffectRegistryResult<&Effect>;
}
