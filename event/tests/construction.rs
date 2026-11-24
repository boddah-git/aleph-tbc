mod shared;

use event::domain::{DEFAULT_HISTORY_CAPACITY, EventDomain};
use event::interface::{EventBus, EventReader};
use shared::{DamageDealt, bus_with_capacity, commit_damage, damage_amounts};

#[test]
fn given_a_new_bus_when_inspected_then_it_holds_nothing() {
    // Given
    let bus = EventDomain::new();

    // When / Then
    assert_eq!(bus.pending_len(), 0);
    assert_eq!(bus.history_len(), 0);
    assert_eq!(bus.committed_len(), 0);
    assert!(bus.peek().is_none());
}

#[test]
fn given_a_new_bus_when_asked_for_its_capacity_then_it_reports_the_default_capacity() {
    // Given
    let bus = EventDomain::new();

    // When
    let capacity = bus.history_capacity();

    // Then
    assert_eq!(capacity, DEFAULT_HISTORY_CAPACITY);
}

#[test]
fn given_the_default_constructor_when_compared_with_new_then_it_behaves_the_same() {
    // Given
    let bus = EventDomain::default();

    // When / Then
    assert_eq!(
        bus.history_capacity(),
        EventDomain::new().history_capacity()
    );
    assert_eq!(bus.pending_len(), 0);
    assert_eq!(bus.history_len(), 0);
    assert_eq!(bus.committed_len(), 0);
    assert!(bus.peek().is_none());
}

#[test]
fn given_a_custom_capacity_when_asked_then_the_bus_reports_exactly_that_capacity() {
    for requested in [1, 2, 7, 10_000] {
        // Given
        let bus = bus_with_capacity(requested);

        // When
        let reported = bus.history_capacity();

        // Then
        assert_eq!(reported.get(), requested);
    }
}

#[test]
fn given_a_new_bus_when_a_reader_is_created_then_it_has_nothing_to_read() {
    // Given
    let bus = EventDomain::new();

    // When
    let mut reader = bus.reader();

    // Then
    assert!(
        reader
            .try_read()
            .expect("an empty history is not an error")
            .is_empty()
    );
    assert_eq!(reader.position(), 0);
}

#[test]
fn given_more_events_than_the_default_capacity_when_committed_then_only_the_default_capacity_is_retained()
 {
    // Given
    let mut bus = EventDomain::new();
    let capacity = DEFAULT_HISTORY_CAPACITY.get();
    let extra = 5;

    // When
    commit_damage(&mut bus, 0..(capacity + extra) as u32);

    // Then
    assert_eq!(bus.history_len(), capacity);
    assert_eq!(bus.committed_len(), capacity + extra);
    let retained = bus.reader().try_read().unwrap();
    assert_eq!(
        damage_amounts(&retained),
        (extra as u32..(capacity + extra) as u32).collect::<Vec<_>>()
    );
}

#[test]
fn given_a_bus_when_events_flow_through_then_counters_track_pending_retained_and_committed() {
    // Given
    let mut bus = bus_with_capacity(100);

    // When: three events are emitted
    for amount in 0..3 {
        bus.emit(DamageDealt { amount });
    }
    // Then
    assert_eq!(
        (bus.pending_len(), bus.history_len(), bus.committed_len()),
        (3, 0, 0)
    );

    // When: one is acknowledged
    let id = bus.peek().unwrap().id();
    bus.acknowledge(id).unwrap();
    // Then
    assert_eq!(
        (bus.pending_len(), bus.history_len(), bus.committed_len()),
        (2, 1, 1)
    );

    // When: the rest are acknowledged
    for _ in 0..2 {
        let id = bus.peek().unwrap().id();
        bus.acknowledge(id).unwrap();
    }
    // Then
    assert_eq!(
        (bus.pending_len(), bus.history_len(), bus.committed_len()),
        (0, 3, 3)
    );
}
