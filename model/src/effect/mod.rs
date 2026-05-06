use getset::{CopyGetters, Getters};
use smallvec::SmallVec;

use crate::events::EventType;

pub mod bank;
pub mod instance;
pub mod tracker;

pub type EffectId = u64;

const MAX_EVENTS: usize = 8;

#[derive(Getters, CopyGetters)]
pub struct Effect {
    #[get_copy = "pub"]
    id: EffectId,

    #[get = "pub"]
    events: SmallVec<[EventType; MAX_EVENTS]>,
}

impl Effect {
    pub fn new(id: EffectId, events: SmallVec<[EventType; MAX_EVENTS]>) -> Self {
        Self { id, events }
    }
}