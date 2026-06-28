use std::collections::{HashMap, HashSet};

use interfaces::{domain::event::EventDomain, error::event_error::{EventError, EventResult}};
use model::{combatant::CombatantId, events::{Event, EventType}};

pub struct DefaultEventDomain {
    recorder: HashMap<(CombatantId, EventType), Event>,
    is_recording: bool
}

impl EventDomain for DefaultEventDomain {
    fn begin_recording(&mut self) -> EventResult<()> {
        if self.is_recording {
            return Err(EventError::EventRecordingAlreadyStarted);
        }
        
        self.recorder.clear();
        self.is_recording = true;
        Ok(())
    }

    fn end_recording(&mut self) -> EventResult<()> {
        if !self.is_recording {
            return Err(EventError::EventRecordingNotStarted);
        }

        self.is_recording = false;
        Ok(())
    }

    fn emit(&mut self, event: Event) -> EventResult<()> {
        todo!()

    }

    fn can_trigger(&self, combatant: CombatantId, event: EventType) -> bool {
        self.is_recording && !self.recorder.contains_key(&(combatant, event))
    }

}