use core::ids::EffectId;

use crate::{error::registry::EffectRegistryError, model::Effect};

pub type EffectRegistryResult<T> = Result<T, EffectRegistryError>;

pub trait EffectRegistry {
    fn register(&mut self, effect: Effect) -> EffectRegistryResult<()>;
    fn get_data(&self, effect: EffectId) -> EffectRegistryResult<&Effect>;
}
