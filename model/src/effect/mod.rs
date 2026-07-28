use std::hash::Hash;

use getset::{CopyGetters, Getters};
use smallvec::SmallVec;

use crate::{combatant::CombatantId, events::EventType};

pub type EffectId = u64;

const MAX_EVENTS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecastPolicy {
    RefreshDuration,
    AddStack,
    RefreshAndStack,
    Ignore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectIdentity {
    Global,
    PerCaster,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum Caster {
    Combatant(CombatantId),
    Item,
    Terrain,
}

#[derive(Debug, Getters, CopyGetters, Clone, PartialEq, Eq)]
pub struct Effect {
    #[get_copy = "pub"]
    effect_id: EffectId,
    #[get = "pub"]
    events: SmallVec<[EventType; MAX_EVENTS]>,

    #[get_copy = "pub"]
    recast_policy: RecastPolicy,
    #[get_copy = "pub"]
    identity: EffectIdentity,
    #[get_copy = "pub"]
    max_stacks: Option<usize>,
}

impl Effect {
    pub fn new<I>(
        effect_id: EffectId,
        events: I,
        recast_policy: RecastPolicy,
        identity: EffectIdentity,
        max_stacks: Option<usize>,
    ) -> Self
    where
        I: IntoIterator<Item = EventType>,
    {
        Self {
            effect_id,
            events: events.into_iter().collect(),
            recast_policy,
            identity,
            max_stacks,
        }
    }
}

impl Hash for Effect {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.effect_id.hash(state);
    }
}
