use std::collections::hash_map;

use crate::{
    effect::{
        bank::EffectBank,
        instance::{EffectInstance, EffectInstanceId},
    },
    events::EventType,
};

impl EffectBank {
    pub fn insert(
        &mut self,
        instance: EffectInstance,
        events: impl IntoIterator<Item = EventType>,
    ) {
        let id = instance.instance_id();

        for event in events {
            self.events.entry(event).or_default().insert(id);
        }

        self.by_effect
            .entry(instance.effect_id())
            .or_default()
            .insert(id);

        if let Some(source) = instance.source_id() {
            self.by_source.entry(source).or_default().insert(id);
        }

        self.instances.insert(id, instance);
    }

    pub fn delete(&mut self, id: &EffectInstanceId) -> Option<EffectInstance> {
        let instance = self.instances.remove(id)?;

        let effect_id = instance.effect_id();
        if let hash_map::Entry::Occupied(mut entry) = self.by_effect.entry(effect_id) {
            entry.get_mut().remove(id);
            if entry.get().is_empty() {
                entry.remove();
            }
        }

        if let Some(source) = instance.source_id() {
            if let hash_map::Entry::Occupied(mut entry) = self.by_source.entry(source) {
                entry.get_mut().remove(id);
                if entry.get().is_empty() {
                    entry.remove();
                }
            }
        }

        self.events.retain(|_, set| {
            set.remove(id);
            !set.is_empty()
        });

        Some(instance)
    }
}
