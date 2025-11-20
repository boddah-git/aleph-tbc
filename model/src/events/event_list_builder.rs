use crate::enums::event_type::{Event, EventList};

pub struct EventListBuilder {
    vec: EventList,
}

impl EventListBuilder {
    pub fn new() -> Self {
        Self { vec: Vec::new() }
    }

    pub fn add(mut self, data: Event) -> Self {
        self.vec.push(data);
        self
    }

    pub fn build(self) -> EventList {
        self.vec
    }
}
