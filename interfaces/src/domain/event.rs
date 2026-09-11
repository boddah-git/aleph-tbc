use model::events::{Event, EventTarget, EventType};

use crate::error::event_error::EventResult;

pub trait EventDomain {
    fn begin_ctx(&mut self) -> EventResult<()>;

    fn end_ctx(&mut self) -> EventResult<()>;

    fn emit(&mut self, event: Event) -> EventResult<()>;

    fn can_trigger(&self, target: EventTarget, event: EventType) -> bool;
}
