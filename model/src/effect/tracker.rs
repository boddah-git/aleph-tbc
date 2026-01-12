use std::collections::HashSet;

use crate::{combatant::CombatantId, enums::event_type::EventType};

#[derive(Debug, Clone, Default)]
pub struct EventTracker {
    fired_events: HashSet<(EventType, CombatantId)>,
}

impl EventTracker {
    pub fn new() -> Self {
        Self {
            fired_events: HashSet::new(),
        }
    }
}

impl EventTracker {
    pub fn can_trigger(&self, event_type: &EventType, combatant_id: &CombatantId) -> bool {
        !self
            .fired_events
            .contains(&(event_type.clone(), *combatant_id))
    }

    pub fn is_empty(&self) -> bool {
        self.fired_events.is_empty()
    }

    pub fn fired_count(&self) -> usize {
        self.fired_events.len()
    }
}

#[cfg(feature = "mutable")]
impl EventTracker {
    pub fn mark_fired(&mut self, event_type: EventType, combatant_id: CombatantId) {
        self.fired_events.insert((event_type, combatant_id));
    }

    pub fn clear(&mut self) {
        self.fired_events.clear();
    }
}
