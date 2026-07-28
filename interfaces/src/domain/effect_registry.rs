use model::effect::{Effect, EffectId};

use crate::error::effect_registry_error::EffectRegistryResult;

pub trait EffectRegistry {
    fn register(&mut self, effect: Effect) -> EffectRegistryResult<()>;
    fn get_data(&self, effect: EffectId) -> EffectRegistryResult<&Effect>;
}
