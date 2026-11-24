use std::any::Any;

use crate::{
    error::EventError,
    model::{EventId, EventRecord},
};

pub type EventResult<T> = Result<T, EventError>;

pub trait EventBus {
    fn emit<T: Any + Send + Sync>(&mut self, event: T) -> EventId;
    fn emit_child<T: Any + Send + Sync>(&mut self, event: T) -> EventResult<EventId>;

    fn peek(&self) -> Option<&EventRecord>;
    fn acknowledge(&mut self, id: EventId) -> EventResult<()>;
}

pub trait EventReader {
    fn try_read(&mut self) -> EventResult<Vec<EventRecord>>;
    fn read(&mut self) -> EventResult<Vec<EventRecord>>;
}
