use aleph_core::ids::EffectId;

use rustc_hash::FxHashMap;
use std::collections::hash_map::Entry;

use crate::{
    error::registry::EffectRegistryError,
    interface::registry::{EffectRegistry, EffectRegistryResult},
    model::Effect,
};

/// An [`EffectRegistry`] backed by a hash map.
#[derive(Debug, Default)]
pub struct InMemoryEffectRegistry {
    registry: FxHashMap<EffectId, Effect>,
}

impl InMemoryEffectRegistry {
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

impl EffectRegistry for InMemoryEffectRegistry {
    fn register(&mut self, effect: Effect) -> EffectRegistryResult<()> {
        let id = effect.effect_id();

        match self.registry.entry(id) {
            Entry::Occupied(_) => Err(EffectRegistryError::EffectAlreadyRegistered(id)),
            Entry::Vacant(entry) => {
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
