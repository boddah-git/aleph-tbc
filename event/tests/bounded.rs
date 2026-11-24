//! Contract: the committed history is a bounded window. The oldest events are evicted
//! when it is full, acknowledging is never blocked by readers, and a reader that falls
//! behind is told exactly how much it missed (it is never skipped silently).

mod shared;

use std::sync::Arc;

use event::error::EventError;
use event::interface::{EventBus, EventReader};
use shared::{DamageDealt, acknowledge_next, bus_with_capacity, commit_damage, damage_amounts};

// --------------------------------------------------------------- the window

#[test]
fn given_a_full_history_when_more_events_commit_then_the_window_never_exceeds_capacity_and_keeps_the_newest()
 {
    // Given
    let mut bus = bus_with_capacity(3);

    // When
    commit_damage(&mut bus, 0..10);

    // Then
    assert_eq!(bus.history_len(), 3);
    assert_eq!(bus.committed_len(), 10);
    assert_eq!(bus.history_capacity().get(), 3);
    assert_eq!(damage_amounts(&bus.reader().try_read().unwrap()), [7, 8, 9]);
}

#[test]
fn given_exactly_as_many_commits_as_capacity_when_inspected_then_nothing_has_been_evicted() {
    // Given
    let mut bus = bus_with_capacity(3);

    // When
    commit_damage(&mut bus, 0..3);

    // Then
    assert_eq!(bus.history_len(), 3);
    assert_eq!(damage_amounts(&bus.reader().try_read().unwrap()), [0, 1, 2]);
}

#[test]
fn given_a_capacity_of_one_when_events_commit_then_only_the_latest_is_retained() {
    // Given
    let mut bus = bus_with_capacity(1);

    // When
    commit_damage(&mut bus, 0..5);

    // Then
    assert_eq!(bus.history_len(), 1);
    assert_eq!(bus.committed_len(), 5);
    assert_eq!(damage_amounts(&bus.reader().try_read().unwrap()), [4]);
}

#[test]
fn given_a_full_history_when_events_are_acknowledged_then_acknowledging_is_never_blocked_by_a_stalled_reader()
 {
    // Given
    let mut bus = bus_with_capacity(1);
    let _stalled = bus.reader();

    // When
    let ids = commit_damage(&mut bus, 0..100);

    // Then
    assert_eq!(ids.len(), 100);
    assert_eq!(bus.committed_len(), 100);
    assert_eq!(bus.pending_len(), 0);
}

#[test]
fn given_a_full_history_when_events_are_evicted_then_pending_events_are_untouched() {
    // Given
    let mut bus = bus_with_capacity(1);
    for amount in 1..=3 {
        bus.emit(DamageDealt { amount });
    }

    // When
    acknowledge_next(&mut bus);
    acknowledge_next(&mut bus);

    // Then
    assert_eq!(bus.pending_len(), 1);
    assert_eq!(
        bus.peek()
            .unwrap()
            .downcast_ref::<DamageDealt>()
            .unwrap()
            .amount,
        3
    );
}

// ---------------------------------------------------------------- new readers

#[test]
fn given_evicted_history_when_a_reader_is_created_then_it_starts_at_the_oldest_retained_event() {
    // Given
    let mut bus = bus_with_capacity(2);
    commit_damage(&mut bus, 0..5);

    // When
    let mut reader = bus.reader();

    // Then
    assert_eq!(reader.position(), 3);
    assert_eq!(damage_amounts(&reader.try_read().unwrap()), [3, 4]);
}

#[test]
fn given_evicted_history_when_a_reader_at_the_end_is_created_then_it_only_sees_future_events() {
    // Given
    let mut bus = bus_with_capacity(2);
    commit_damage(&mut bus, 0..5);

    // When
    let mut live = bus.reader_at_end();

    // Then
    assert_eq!(live.position(), 5);
    assert!(live.try_read().unwrap().is_empty());
    commit_damage(&mut bus, [100]);
    assert_eq!(damage_amounts(&live.try_read().unwrap()), [100]);
}

// ----------------------------------------------------------------- gaps

#[test]
fn given_a_reader_that_keeps_up_when_events_are_evicted_behind_it_then_it_never_sees_a_gap() {
    // Given
    let mut bus = bus_with_capacity(2);
    let mut reader = bus.reader();
    let mut seen = vec![];

    // When
    for amount in 0..20 {
        commit_damage(&mut bus, [amount]);
        seen.extend(damage_amounts(&reader.try_read().unwrap()));
    }

    // Then
    assert_eq!(seen, (0..20).collect::<Vec<_>>());
}

#[test]
fn given_a_reader_exactly_at_the_edge_of_the_window_when_reading_then_there_is_no_gap() {
    // Given
    let mut bus = bus_with_capacity(3);
    let mut reader = bus.reader();
    commit_damage(&mut bus, 0..3);

    // When
    let batch = reader.try_read();

    // Then
    assert_eq!(damage_amounts(&batch.unwrap()), [0, 1, 2]);
}

#[test]
fn given_a_reader_one_event_past_the_edge_of_the_window_when_reading_then_it_misses_exactly_one() {
    // Given
    let mut bus = bus_with_capacity(3);
    let mut reader = bus.reader();
    commit_damage(&mut bus, 0..4);

    // When
    let result = reader.try_read();

    // Then
    assert!(matches!(result, Err(EventError::HistoryGap { missed: 1 })));
}

#[test]
fn given_a_reader_that_fell_behind_when_reading_then_it_gets_a_gap_and_then_resumes_at_the_oldest_retained_event()
 {
    // Given
    let mut bus = bus_with_capacity(3);
    let mut reader = bus.reader();
    commit_damage(&mut bus, 0..10);

    // When
    let gap = reader.try_read();

    // Then: it is told how much it missed, and moved to the oldest retained event
    assert!(matches!(gap, Err(EventError::HistoryGap { missed: 7 })));
    assert_eq!(reader.position(), bus.committed_len() - bus.history_len());

    // And the next read simply continues from there
    assert_eq!(damage_amounts(&reader.try_read().unwrap()), [7, 8, 9]);
    assert!(reader.try_read().unwrap().is_empty());
}

#[test]
fn given_a_partially_caught_up_reader_when_it_falls_behind_then_the_gap_counts_only_what_it_never_saw()
 {
    // Given
    let mut bus = bus_with_capacity(3);
    let mut reader = bus.reader();
    commit_damage(&mut bus, 0..2);
    assert_eq!(damage_amounts(&reader.try_read().unwrap()), [0, 1]);

    // When: 6 more commits push the window to positions 5..8
    commit_damage(&mut bus, 2..8);
    let gap = reader.try_read();

    // Then: positions 2, 3 and 4 were never seen
    assert!(matches!(gap, Err(EventError::HistoryGap { missed: 3 })));
    assert_eq!(damage_amounts(&reader.try_read().unwrap()), [5, 6, 7]);
}

#[test]
fn given_a_reader_that_falls_behind_repeatedly_when_reading_then_each_gap_is_reported_separately() {
    // Given
    let mut bus = bus_with_capacity(2);
    let mut reader = bus.reader();

    // When / Then: first overrun
    commit_damage(&mut bus, 0..5);
    assert!(matches!(
        reader.try_read(),
        Err(EventError::HistoryGap { missed: 3 })
    ));
    assert_eq!(damage_amounts(&reader.try_read().unwrap()), [3, 4]);

    // When / Then: second overrun
    commit_damage(&mut bus, 5..10);
    assert!(matches!(
        reader.try_read(),
        Err(EventError::HistoryGap { missed: 3 })
    ));
    assert_eq!(damage_amounts(&reader.try_read().unwrap()), [8, 9]);
}

#[test]
fn given_a_reader_created_at_the_end_when_it_stalls_past_the_capacity_then_the_gap_counts_the_events_beyond_the_window()
 {
    // Given
    let mut bus = bus_with_capacity(3);
    commit_damage(&mut bus, 0..5);
    let mut live = bus.reader_at_end();

    // When: 5 more commits, two more than the window holds
    commit_damage(&mut bus, 5..10);
    let gap = live.try_read();

    // Then
    assert!(matches!(gap, Err(EventError::HistoryGap { missed: 2 })));
    assert_eq!(damage_amounts(&live.try_read().unwrap()), [7, 8, 9]);
}

#[test]
fn given_a_reader_that_fell_behind_when_using_the_blocking_read_then_it_reports_the_gap_instead_of_waiting()
 {
    // Given
    let mut bus = bus_with_capacity(1);
    let mut reader = bus.reader();
    commit_damage(&mut bus, 0..4);

    // When
    let gap = reader.read();

    // Then
    assert!(matches!(gap, Err(EventError::HistoryGap { missed: 3 })));
    assert_eq!(damage_amounts(&reader.read().unwrap()), [3]);
}

// ------------------------------------------------------------- payload lifetime

#[test]
fn given_events_leaving_the_window_when_nobody_else_holds_them_then_their_payloads_are_released() {
    // Given
    struct Probe(#[allow(dead_code)] Arc<()>);
    let mut bus = bus_with_capacity(1);
    let evicted = Arc::new(());
    let retained = Arc::new(());

    // When
    bus.emit(Probe(Arc::clone(&evicted)));
    acknowledge_next(&mut bus);
    assert_eq!(Arc::strong_count(&evicted), 2); // still retained in the window
    bus.emit(Probe(Arc::clone(&retained)));
    acknowledge_next(&mut bus);

    // Then
    assert_eq!(Arc::strong_count(&evicted), 1); // evicted, so the bus let go of it
    assert_eq!(Arc::strong_count(&retained), 2); // newest is still retained
}

#[test]
fn given_a_reader_holding_a_record_when_it_is_evicted_then_the_record_stays_valid_until_the_reader_drops_it()
 {
    // Given
    struct Probe(#[allow(dead_code)] Arc<()>);
    let mut bus = bus_with_capacity(1);
    let mut reader = bus.reader();
    let payload = Arc::new(());
    bus.emit(Probe(Arc::clone(&payload)));
    acknowledge_next(&mut bus);
    let batch = reader.try_read().unwrap();

    // When: the window moves on
    commit_damage(&mut bus, [1]);

    // Then: the reader's copy keeps the payload alive and usable
    assert_eq!(Arc::strong_count(&payload), 2);
    assert!(batch[0].downcast_ref::<Probe>().is_some());
    drop(batch);
    assert_eq!(Arc::strong_count(&payload), 1);
}
