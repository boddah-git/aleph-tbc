use aleph_core::ids::EffectId;
use std::{any::TypeId, hash::Hash};

use getset::{CopyGetters, Getters};
use smallvec::SmallVec;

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

#[derive(Debug, Getters, CopyGetters, Clone, PartialEq, Eq)]
pub struct Effect {
    #[get_copy = "pub"]
    effect_id: EffectId,
    #[get = "pub"]
    events: SmallVec<[TypeId; MAX_EVENTS]>,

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
        I: IntoIterator<Item = TypeId>,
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
