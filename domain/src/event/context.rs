use std::collections::VecDeque;

use model::events::{Event, EventTarget, EventType};
use rustc_hash::FxHashSet;

pub(crate) const MAX_EVENTS_PER_CONTEXT: usize = 10000;

pub struct EventContext {
    pub(crate) queue: VecDeque<Event>,
    pub(crate) triggered: FxHashSet<(EventTarget, EventType)>,
    pub(crate) processed_events: usize,
}

impl EventContext {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::new(),
            triggered: FxHashSet::default(),
            processed_events: 0,
        }
    }

    pub fn try_trigger(&mut self, target: EventTarget, event_type: EventType) -> bool {
        self.triggered.insert((target, event_type))
    }
}
