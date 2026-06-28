use model::{combatant::CombatantId, events::{Event, EventType}};

use crate::error::event_error::EventResult;

pub trait EventDomain {
    fn begin_recording(&mut self) -> EventResult<()>;

    fn end_recording(&mut self) -> EventResult<()>;

    fn emit(
        &mut self,
        event: Event,
    ) -> EventResult<()>;

    fn can_trigger(
        &self,
        combatant: CombatantId,
        event: EventType,
    ) -> bool;
}