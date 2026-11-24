#![allow(dead_code)]

use std::num::NonZeroUsize;

use event::domain::EventDomain;
use event::interface::EventBus;
use event::model::{EventId, EventRecord};

/// Two payload types with an identical shape, to prove events are told apart by type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DamageDealt {
    pub amount: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectApplied {
    pub amount: u32,
}

/// A zero-sized payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnEnded;

/// A heap-owning payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Announcement(pub String);

pub fn capacity(n: usize) -> NonZeroUsize {
    NonZeroUsize::new(n).expect("capacity must be non-zero")
}

pub fn bus_with_capacity(n: usize) -> EventDomain {
    EventDomain::with_history_capacity(capacity(n))
}

/// Acknowledges the in-flight event and returns its id.
pub fn acknowledge_next(bus: &mut EventDomain) -> EventId {
    let id = bus.peek().expect("an event should be in flight").id();
    bus.acknowledge(id)
        .expect("acknowledging the in-flight event should succeed");
    id
}

/// Emits one `DamageDealt` per amount and acknowledges each right away,
/// so every one of them ends up committed. Returns the ids in commit order.
pub fn commit_damage(
    bus: &mut EventDomain,
    amounts: impl IntoIterator<Item = u32>,
) -> Vec<EventId> {
    amounts
        .into_iter()
        .map(|amount| {
            bus.emit(DamageDealt { amount });
            acknowledge_next(bus)
        })
        .collect()
}

pub fn damage_amounts(records: &[EventRecord]) -> Vec<u32> {
    records
        .iter()
        .map(|record| {
            record
                .downcast_ref::<DamageDealt>()
                .expect("expected a DamageDealt record")
                .amount
        })
        .collect()
}
