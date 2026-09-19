use crate::model::Event;

pub type EventList = Vec<Event>;

pub struct EventListBuilder {
    vec: EventList,
}

impl EventListBuilder {
    pub fn new() -> Self {
        Self { vec: Vec::new() }
    }

    pub(crate) fn add(mut self, data: Event) -> Self {
        self.vec.push(data);
        self
    }

    pub fn build(self) -> EventList {
        self.vec
    }
}
