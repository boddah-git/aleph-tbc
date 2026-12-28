use std::any::{Any, TypeId};

use crate::{
    interface::{EventReader, EventResult},
    model::EventRecord,
};

/// Which event types a listener wants. A new filter accepts nothing.
#[derive(Debug, Clone, Default)]
pub struct EventFilter {
    types: Vec<TypeId>,
}

impl EventFilter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Also accept events of type `T`.
    pub fn of<T: Any>(mut self) -> Self {
        self.types.push(TypeId::of::<T>());
        self
    }

    pub fn matches(&self, record: &EventRecord) -> bool {
        self.types.contains(&record.event_type())
    }
}

/// An [`EventReader`] that only yields the events its filter accepts.
pub struct FilteredReader<R> {
    reader: R,
    filter: EventFilter,
}

impl<R: EventReader> FilteredReader<R> {
    pub fn new(reader: R, filter: EventFilter) -> Self {
        Self { reader, filter }
    }

    fn keep(&self, mut records: Vec<EventRecord>) -> Vec<EventRecord> {
        records.retain(|record| self.filter.matches(record));
        records
    }
}

impl<R: EventReader> EventReader for FilteredReader<R> {
    fn try_read(&mut self) -> EventResult<Vec<EventRecord>> {
        let records = self.reader.try_read()?;
        Ok(self.keep(records))
    }

    /// Sleeps until at least one matching event arrives.
    fn read(&mut self) -> EventResult<Vec<EventRecord>> {
        loop {
            let records = self.reader.read()?;
            let records = self.keep(records);
            if !records.is_empty() {
                return Ok(records);
            }
        }
    }
}
