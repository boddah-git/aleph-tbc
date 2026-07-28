use interfaces::{
    domain::effect_registry::EffectRegistry,
    error::effect_registry_error::{EffectRegistryError, EffectRegistryResult},
};
use model::effect::{Effect, EffectId};
use rustc_hash::FxHashMap;

pub struct DefaultEffectRegistry {
    registry: FxHashMap<EffectId, Effect>,
}

impl DefaultEffectRegistry {
    pub fn new<I>(effects: I) -> Self
    where
        I: IntoIterator<Item = Effect>,
    {
        Self {
            registry: effects
                .into_iter()
                .map(|effect| (effect.effect_id(), effect))
                .collect(),
        }
    }
}

impl EffectRegistry for DefaultEffectRegistry {
    fn register(&mut self, effect: Effect) -> EffectRegistryResult<()> {
        let id = effect.effect_id();

        match self.registry.entry(id) {
            std::collections::hash_map::Entry::Occupied(_) => {
                Err(EffectRegistryError::EffectAlreadyRegistered(id))
            }
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(effect);
                Ok(())
            }
        }
    }

    fn get_data(&self, effect: EffectId) -> EffectRegistryResult<&Effect> {
        self.registry
            .get(&effect)
            .ok_or(EffectRegistryError::EffectNotFound(effect))
    }
}
