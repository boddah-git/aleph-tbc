use std::{
    collections::{
        hash_map,
        hash_set::{self},
    },
    iter,
};

use crate::{
    combatant::CombatantId,
    effect::{
        effect::EffectId,
        instance::{EffectInstance, EffectInstanceId},
    },
    events::EventType,
};

#[derive(Default)]
pub struct EffectQuery<'a> {
    pub event: Option<&'a EventType>,
    pub effect_id: Option<&'a EffectId>,
    pub source: Option<&'a CombatantId>,
}

impl<'a> EffectQuery<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn event(mut self, event: &'a EventType) -> Self {
        self.event = Some(event);
        self
    }

    pub fn effect(mut self, effect_id: &'a EffectId) -> Self {
        self.effect_id = Some(effect_id);
        self
    }

    pub fn source(mut self, source: &'a CombatantId) -> Self {
        self.source = Some(source);
        self
    }
}

pub enum BaseIter<'a> {
    Event(hash_set::Iter<'a, EffectInstanceId>),
    Effect(hash_set::Iter<'a, EffectInstanceId>),
    Source(hash_set::Iter<'a, EffectInstanceId>),
    All(hash_map::Keys<'a, EffectInstanceId, EffectInstance>),
    Empty(iter::Empty<&'a EffectInstanceId>),
}

impl<'a> Iterator for BaseIter<'a> {
    type Item = &'a EffectInstanceId;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            BaseIter::Event(iter) | BaseIter::Effect(iter) | BaseIter::Source(iter) => iter.next(),
            BaseIter::All(iter) => iter.next(),
            BaseIter::Empty(iter) => iter.next(),
        }
    }
}
