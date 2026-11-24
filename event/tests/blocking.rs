//! Contract: a blocking read parks until something is committed (no spinning), every
//! blocked reader is woken, dropping the bus closes the history after readers drain it,
//! and the whole thing is safe to use across threads.

mod shared;

use std::sync::Arc;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use event::domain::EventDomain;
use event::error::EventError;
use event::interface::{EventBus, EventReader, EventResult};
use event::model::EventRecord;
use shared::{DamageDealt, acknowledge_next, bus_with_capacity, commit_damage, damage_amounts};

/// Starts a thread that performs one blocking `read`, waits until that thread is running,
/// and gives it time to park. A correct blocking read never finishes during this time.
fn spawn_blocked_read<R>(mut reader: R) -> JoinHandle<EventResult<Vec<EventRecord>>>
where
    R: EventReader + Send + 'static,
{
    let (started_tx, started_rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        started_tx.send(()).unwrap();
        reader.read()
    });
    started_rx.recv().unwrap();
    thread::sleep(Duration::from_millis(100));
    handle
}

// ----------------------------------------------------------- blocking read

#[test]
fn given_a_caught_up_reader_when_blocking_read_is_called_then_it_waits_until_an_event_is_acknowledged()
 {
    // Given
    let mut bus = EventDomain::new();
    let handle = spawn_blocked_read(bus.reader());
    assert!(
        !handle.is_finished(),
        "read must wait while the history is empty"
    );

    // When
    bus.emit(DamageDealt { amount: 42 });
    assert!(
        !handle.is_finished(),
        "an emitted but unacknowledged event must not wake the reader"
    );
    acknowledge_next(&mut bus);

    // Then
    let batch = handle.join().unwrap().unwrap();
    assert_eq!(damage_amounts(&batch), [42]);
}

#[test]
fn given_several_blocked_readers_when_one_event_is_acknowledged_then_every_reader_is_woken() {
    // Given
    let mut bus = EventDomain::new();
    let handles: Vec<_> = (0..3).map(|_| spawn_blocked_read(bus.reader())).collect();
    assert!(handles.iter().all(|h| !h.is_finished()));

    // When
    commit_damage(&mut bus, [7]);

    // Then
    for handle in handles {
        let batch = handle.join().unwrap().unwrap();
        assert_eq!(damage_amounts(&batch), [7]);
    }
}

#[test]
fn given_a_blocked_reader_when_the_writer_keeps_working_then_the_writer_is_never_stalled_by_it() {
    // Given
    let mut bus = EventDomain::new();
    let handle = spawn_blocked_read(bus.reader());

    // When: the writer uses every operation while a reader is parked
    let first = bus.emit(DamageDealt { amount: 1 });
    let child = bus.emit_child(DamageDealt { amount: 2 }).unwrap();
    assert_eq!(bus.peek().unwrap().id(), first);
    bus.acknowledge(first).unwrap();
    bus.acknowledge(child).unwrap();

    // Then
    let batch = handle.join().unwrap().unwrap();
    assert!(!batch.is_empty());
    assert_eq!(bus.committed_len(), 2);
}

// ----------------------------------------------------------------- shutdown

#[test]
fn given_a_blocked_reader_when_the_bus_is_dropped_then_the_reader_is_released_with_history_closed()
{
    // Given
    let bus = EventDomain::new();
    let handle = spawn_blocked_read(bus.reader());
    assert!(!handle.is_finished());

    // When
    drop(bus);

    // Then
    assert!(matches!(
        handle.join().unwrap(),
        Err(EventError::HistoryClosed)
    ));
}

#[test]
fn given_a_dropped_bus_when_a_reader_drains_then_it_gets_the_remaining_events_before_history_closed()
 {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    commit_damage(&mut bus, [1, 2, 3]);
    drop(bus);

    // When / Then
    assert_eq!(damage_amounts(&reader.read().unwrap()), [1, 2, 3]);
    assert!(matches!(reader.read(), Err(EventError::HistoryClosed)));
    assert!(matches!(reader.read(), Err(EventError::HistoryClosed)));
}

#[test]
fn given_a_dropped_bus_when_reading_without_blocking_then_leftovers_are_returned_and_then_it_is_simply_empty()
 {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    commit_damage(&mut bus, [1, 2]);
    drop(bus);

    // When / Then
    assert_eq!(damage_amounts(&reader.try_read().unwrap()), [1, 2]);
    assert!(reader.try_read().unwrap().is_empty());
}

#[test]
fn given_events_that_were_never_acknowledged_when_the_bus_is_dropped_then_readers_never_see_them() {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    bus.emit(DamageDealt { amount: 1 });
    bus.emit(DamageDealt { amount: 2 });
    drop(bus);

    // When
    let result = reader.read();

    // Then
    assert!(matches!(result, Err(EventError::HistoryClosed)));
}

#[test]
fn given_a_closed_bus_and_a_reader_that_fell_behind_when_reading_then_the_gap_is_reported_before_history_closed()
 {
    // Given
    let mut bus = bus_with_capacity(2);
    let mut reader = bus.reader();
    commit_damage(&mut bus, 0..5);
    drop(bus);

    // When / Then
    assert!(matches!(
        reader.read(),
        Err(EventError::HistoryGap { missed: 3 })
    ));
    assert_eq!(damage_amounts(&reader.read().unwrap()), [3, 4]);
    assert!(matches!(reader.read(), Err(EventError::HistoryClosed)));
}

#[test]
fn given_a_dropped_bus_when_readers_hold_records_then_the_records_remain_usable() {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    commit_damage(&mut bus, [5]);
    let batch = reader.try_read().unwrap();

    // When
    drop(bus);

    // Then
    assert_eq!(damage_amounts(&batch), [5]);
}

#[test]
fn given_a_dropped_bus_when_nothing_else_holds_its_events_then_their_payloads_are_released() {
    // Given
    struct Probe(#[allow(dead_code)] Arc<()>);
    let mut bus = EventDomain::new();
    let committed = Arc::new(());
    let pending = Arc::new(());
    bus.emit(Probe(Arc::clone(&committed)));
    acknowledge_next(&mut bus);
    bus.emit(Probe(Arc::clone(&pending)));
    assert_eq!(Arc::strong_count(&committed), 2);
    assert_eq!(Arc::strong_count(&pending), 2);

    // When
    drop(bus);

    // Then
    assert_eq!(Arc::strong_count(&committed), 1);
    assert_eq!(Arc::strong_count(&pending), 1);
}

// -------------------------------------------------------------- concurrency

#[test]
fn given_the_bus_readers_and_records_when_checked_then_they_can_be_sent_across_threads() {
    fn assert_send<T: Send>(_: &T) {}
    fn assert_send_sync<T: Send + Sync>(_: &T) {}

    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    commit_damage(&mut bus, [1]);
    let batch = reader.try_read().unwrap();

    // When / Then (compile-time contract)
    assert_send(&bus);
    assert_send(&reader);
    assert_send_sync(&batch[0]);
}

#[test]
fn given_many_readers_on_other_threads_when_the_writer_commits_then_every_reader_sees_every_event_in_order()
 {
    // Given
    const EVENTS: u32 = 500;
    let mut bus = bus_with_capacity(1024);
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let mut reader = bus.reader();
            thread::spawn(move || {
                let mut seen = Vec::new();
                while seen.len() < EVENTS as usize {
                    seen.extend(damage_amounts(&reader.read().unwrap()));
                }
                seen
            })
        })
        .collect();

    // When
    commit_damage(&mut bus, 0..EVENTS);

    // Then
    let expected: Vec<u32> = (0..EVENTS).collect();
    for handle in handles {
        assert_eq!(handle.join().unwrap(), expected);
    }
}

#[test]
fn given_a_writer_on_another_thread_when_it_finishes_then_the_reader_collects_everything_and_ends_with_history_closed()
 {
    // Given
    const EVENTS: u32 = 200;
    let mut bus = bus_with_capacity(1024);
    let mut reader = bus.reader();

    // When
    let writer = thread::spawn(move || {
        commit_damage(&mut bus, 0..EVENTS);
        // `bus` is dropped here, closing the history
    });
    let mut seen = Vec::new();
    loop {
        match reader.read() {
            Ok(batch) => seen.extend(damage_amounts(&batch)),
            Err(EventError::HistoryClosed) => break,
            Err(other) => panic!("unexpected error: {other}"),
        }
    }
    writer.join().unwrap();

    // Then
    assert_eq!(seen, (0..EVENTS).collect::<Vec<_>>());
}
