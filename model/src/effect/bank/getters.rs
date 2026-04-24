use std::collections::HashSet;

use delegate::delegate;

use crate::effect::{
    bank::{
        EffectBank,
        query::{BaseIter, EffectQuery},
    },
    effect::EffectId,
    instance::{EffectInstance, EffectInstanceId},
};

impl EffectBank {
    fn matches<'a>(&'a self, instance: &EffectInstance, query: &EffectQuery<'a>) -> bool {
        query
            .effect_id
            .map_or(true, |id| instance.effect_id() == *id)
            && query
                .source
                .map_or(true, |s| instance.source_id() == Some(*s))
    }

    fn base_ids<'a>(&'a self, query: &EffectQuery<'a>) -> BaseIter<'a> {
        if let Some(event) = query.event {
            return self
                .events
                .get(event)
                .map(|s| BaseIter::Event(s.iter()))
                .unwrap_or_else(|| BaseIter::Empty(std::iter::empty()));
        }

        if let Some(effect_id) = query.effect_id {
            return self
                .by_effect
                .get(effect_id)
                .map(|s| BaseIter::Effect(s.iter()))
                .unwrap_or_else(|| BaseIter::Empty(std::iter::empty()));
        }

        if let Some(source) = query.source {
            return self
                .by_source
                .get(source)
                .map(|s| BaseIter::Source(s.iter()))
                .unwrap_or_else(|| BaseIter::Empty(std::iter::empty()));
        }

        BaseIter::All(self.instances.keys())
    }

    pub fn query<'a>(&'a self, query: EffectQuery<'a>) -> impl Iterator<Item = &'a EffectInstance> {
        self.base_ids(&query)
            .filter_map(|id| self.instances.get(id))
            .filter(move |instance| self.matches(instance, &query))
    }

    pub fn get_instance(&self, instance_id: EffectInstanceId) -> Option<&EffectInstance> {
        self.instances.get(&instance_id)
    }

    pub fn has_instance(&self, instance_id: EffectInstanceId) -> bool {
        self.instances.contains_key(&instance_id)
    }

    pub fn has_effect(&self, effect_id: &EffectId) -> bool {
        self.by_effect
            .get(effect_id)
            .map_or(false, |set| !set.is_empty())
    }

    pub fn iter(&self) -> impl Iterator<Item = (EffectInstanceId, &EffectInstance)> {
        self.instances.iter().map(|(id, instance)| (*id, instance))
    }

    delegate! {
        to self.instances {
            pub fn len(&self) -> usize;
            pub fn is_empty(&self) -> bool;
            pub fn contains_key(&self, key: &EffectInstanceId) -> bool;
        }
    }
}
