use std::collections::VecDeque;

use interfaces::{
    domain::event::{self, EventDomain},
    error::event_error::{EventError, EventResult},
};
use model::{
    combatant::CombatantId,
    events::{Event, EventTarget, EventType},
};
use rustc_hash::FxHashSet;

use crate::event::context::{self, EventContext, MAX_EVENTS_PER_CONTEXT};

pub struct DefaultEventDomain {
    context: Option<EventContext>,
}

impl EventDomain for DefaultEventDomain {
    fn begin_ctx(&mut self) -> EventResult<()> {
        if self.context.is_some() {
            return Err(EventError::EventRecordingAlreadyStarted);
        }

        self.context = Some(EventContext::new());
        Ok(())
    }

    fn end_ctx(&mut self) -> EventResult<()> {
        if self.context.is_none() {
            return Err(EventError::EventRecordingNotStarted);
        }

        self.context = None;
        Ok(())
    }

    fn emit(&mut self, event: Event) -> EventResult<()> {
        let context = self
            .context
            .as_mut()
            .ok_or(EventError::EventRecordingNotStarted)?;

        context.queue.push_back(event);

        while let Some(event) = context.queue.pop_front() {
            context.processed_events += 1;

            if context.processed_events > MAX_EVENTS_PER_CONTEXT {
                return Err(EventError::EventLimitExceeded);
            }

            let target = event.target();
            let event_type = EventType::from(&event);

            if !context.try_trigger(target, event_type) {
                continue;
            }

            // TODO Dispatch the event
        }

        Ok(())
    }

    fn can_trigger(&self, target: EventTarget, event: EventType) -> bool {
        let Some(context) = &self.context else {
            return false;
        };

        !context.triggered.contains(&(target, event))
    }
}
