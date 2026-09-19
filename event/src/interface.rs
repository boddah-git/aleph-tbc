use crate::{
    error::EventError,
    model::{Event, EventTarget, EventType},
};

pub type EventResult<T> = Result<T, EventError>;

pub trait EventDomain {
    fn begin_ctx(&mut self) -> EventResult<()>;

    fn end_ctx(&mut self) -> EventResult<()>;

    fn emit(&mut self, event: Event) -> EventResult<()>;

    fn can_trigger(&self, target: EventTarget, event: EventType) -> bool;
}
