//! Contract: acknowledged events become a committed history that any number of
//! independent readers can consume without affecting the writer or each other.

mod shared;

use event::domain::EventDomain;
use event::interface::{EventBus, EventReader};
use shared::{
    DamageDealt, EffectApplied, acknowledge_next, bus_with_capacity, commit_damage, damage_amounts,
};

// ------------------------------------------------------------ visibility

#[test]
fn given_a_bus_without_commits_when_reading_then_nothing_is_returned() {
    // Given
    let bus = EventDomain::new();
    let mut reader = bus.reader();

    // When
    let batch = reader.try_read().unwrap();

    // Then
    assert!(batch.is_empty());
    assert_eq!(reader.position(), 0);
}

#[test]
fn given_pending_events_when_reading_then_uncommitted_events_are_invisible() {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    bus.emit(DamageDealt { amount: 1 });
    bus.emit(DamageDealt { amount: 2 });

    // When
    let batch = reader.try_read().unwrap();

    // Then
    assert!(batch.is_empty());
}

#[test]
fn given_an_event_in_flight_when_reading_then_it_is_invisible_until_acknowledged() {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    bus.emit(DamageDealt { amount: 1 });
    let _in_flight = bus.peek().unwrap().id();

    // When / Then
    assert!(reader.try_read().unwrap().is_empty());
    acknowledge_next(&mut bus);
    assert_eq!(damage_amounts(&reader.try_read().unwrap()), [1]);
}

#[test]
fn given_a_committed_event_when_reading_twice_then_it_is_returned_exactly_once() {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    commit_damage(&mut bus, [1]);

    // When
    let first = reader.try_read().unwrap();
    let second = reader.try_read().unwrap();

    // Then
    assert_eq!(damage_amounts(&first), [1]);
    assert!(second.is_empty());
}

// --------------------------------------------------------------- ordering

#[test]
fn given_several_commits_when_reading_then_one_batch_returns_them_in_commit_order() {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    commit_damage(&mut bus, [5, 4, 3, 2, 1]);

    // When
    let batch = reader.try_read().unwrap();

    // Then
    assert_eq!(damage_amounts(&batch), [5, 4, 3, 2, 1]);
}

#[test]
fn given_a_reader_that_already_read_when_more_events_commit_then_only_the_new_ones_are_returned() {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    commit_damage(&mut bus, [1, 2]);
    assert_eq!(reader.try_read().unwrap().len(), 2);

    // When
    commit_damage(&mut bus, [3, 4, 5]);
    let batch = reader.try_read().unwrap();

    // Then
    assert_eq!(damage_amounts(&batch), [3, 4, 5]);
}

#[test]
fn given_unseen_committed_events_when_using_the_blocking_read_then_it_returns_them_immediately() {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    commit_damage(&mut bus, [1, 2, 3]);

    // When
    let batch = reader.read().unwrap();

    // Then
    assert_eq!(damage_amounts(&batch), [1, 2, 3]);
    assert_eq!(reader.position(), 3);
}

#[test]
fn given_a_reader_created_before_any_commit_when_events_commit_later_then_it_sees_them_live() {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();

    // When
    commit_damage(&mut bus, [9]);

    // Then
    assert_eq!(damage_amounts(&reader.try_read().unwrap()), [9]);
}

// -------------------------------------------------------------- positions

#[test]
fn given_a_reader_when_it_consumes_events_then_its_position_counts_the_events_it_has_seen() {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    assert_eq!(reader.position(), 0);

    // When / Then
    commit_damage(&mut bus, [1, 2, 3]);
    reader.try_read().unwrap();
    assert_eq!(reader.position(), 3);

    commit_damage(&mut bus, [4, 5]);
    reader.try_read().unwrap();
    assert_eq!(reader.position(), 5);

    reader.try_read().unwrap();
    assert_eq!(reader.position(), 5);
}

#[test]
fn given_a_reader_at_the_end_when_created_then_its_position_equals_the_committed_count_and_it_sees_only_future_events()
 {
    // Given
    let mut bus = EventDomain::new();
    commit_damage(&mut bus, [1, 2, 3]);

    // When
    let mut live = bus.reader_at_end();

    // Then
    assert_eq!(live.position(), bus.committed_len());
    assert!(live.try_read().unwrap().is_empty());
    commit_damage(&mut bus, [4]);
    assert_eq!(damage_amounts(&live.try_read().unwrap()), [4]);
}

#[test]
fn given_a_late_reader_when_created_then_it_replays_the_whole_retained_history() {
    // Given
    let mut bus = EventDomain::new();
    commit_damage(&mut bus, [1, 2, 3]);

    // When
    let mut late = bus.reader();

    // Then
    assert_eq!(late.position(), 0);
    assert_eq!(damage_amounts(&late.try_read().unwrap()), [1, 2, 3]);
}

// ------------------------------------------------------------ independence

#[test]
fn given_two_readers_when_one_consumes_then_the_other_is_unaffected() {
    // Given
    let mut bus = EventDomain::new();
    let mut fast = bus.reader();
    let mut slow = bus.reader();
    commit_damage(&mut bus, [1, 2, 3]);

    // When
    let fast_batch = fast.try_read().unwrap();

    // Then
    assert_eq!(fast_batch.len(), 3);
    assert_eq!(slow.position(), 0);
    assert_eq!(damage_amounts(&slow.try_read().unwrap()), [1, 2, 3]);
}

#[test]
fn given_a_cloned_cursor_when_the_original_reads_then_the_clone_keeps_its_own_position() {
    // Given
    let mut bus = EventDomain::new();
    let mut original = bus.reader();
    let mut twin = original.clone();
    commit_damage(&mut bus, [1, 2]);

    // When
    original.try_read().unwrap();

    // Then
    assert_eq!(original.position(), 2);
    assert_eq!(twin.position(), 0);
    assert_eq!(damage_amounts(&twin.try_read().unwrap()), [1, 2]);
}

#[test]
fn given_a_cursor_that_already_read_when_cloned_then_the_clone_starts_from_the_same_position() {
    // Given
    let mut bus = EventDomain::new();
    let mut original = bus.reader();
    commit_damage(&mut bus, [1, 2]);
    original.try_read().unwrap();
    let mut twin = original.clone();

    // When
    commit_damage(&mut bus, [3]);

    // Then
    assert_eq!(twin.position(), 2);
    assert_eq!(damage_amounts(&twin.try_read().unwrap()), [3]);
    assert_eq!(damage_amounts(&original.try_read().unwrap()), [3]);
}

#[test]
fn given_a_reader_when_it_reads_then_the_pending_queue_the_in_flight_event_and_acknowledgement_are_unaffected()
 {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    commit_damage(&mut bus, [1]);
    let in_flight = bus.emit(DamageDealt { amount: 2 });
    bus.emit(DamageDealt { amount: 3 });

    // When
    reader.try_read().unwrap();
    reader.try_read().unwrap();

    // Then
    assert_eq!(bus.pending_len(), 2);
    assert_eq!(bus.history_len(), 1);
    assert_eq!(bus.peek().unwrap().id(), in_flight);
    assert!(bus.acknowledge(in_flight).is_ok());
}

#[test]
fn given_events_read_by_one_reader_when_a_later_reader_is_created_then_history_was_not_consumed() {
    // Given
    let mut bus = EventDomain::new();
    let mut first = bus.reader();
    commit_damage(&mut bus, [1, 2]);
    first.try_read().unwrap();

    // When
    let mut second = bus.reader();

    // Then
    assert_eq!(damage_amounts(&second.try_read().unwrap()), [1, 2]);
    assert_eq!(bus.history_len(), 2);
}

// ------------------------------------------------------ record fidelity

#[test]
fn given_a_committed_causal_chain_when_read_then_records_keep_their_ids_payloads_and_causal_metadata()
 {
    // Given
    let mut bus = EventDomain::new();
    let mut reader = bus.reader();
    let root = bus.emit(DamageDealt { amount: 1 });
    let first_child = bus.emit_child(EffectApplied { amount: 2 }).unwrap();
    let second_child = bus.emit_child(EffectApplied { amount: 3 }).unwrap();
    acknowledge_next(&mut bus); // root
    let grandchild = bus.emit_child(DamageDealt { amount: 4 }).unwrap(); // caused by first_child
    acknowledge_next(&mut bus); // first_child
    acknowledge_next(&mut bus); // second_child
    acknowledge_next(&mut bus); // grandchild

    // When
    let batch = reader.try_read().unwrap();

    // Then
    let summary: Vec<_> = batch
        .iter()
        .map(|r| (r.id(), r.cause(), r.root(), r.depth()))
        .collect();
    assert_eq!(
        summary,
        [
            (root, None, root, 0),
            (first_child, Some(root), root, 1),
            (second_child, Some(root), root, 1),
            (grandchild, Some(first_child), root, 2),
        ]
    );
    assert_eq!(
        batch[0].downcast_ref::<DamageDealt>(),
        Some(&DamageDealt { amount: 1 })
    );
    assert_eq!(
        batch[1].downcast_ref::<EffectApplied>(),
        Some(&EffectApplied { amount: 2 })
    );
    assert_eq!(
        batch[2].downcast_ref::<EffectApplied>(),
        Some(&EffectApplied { amount: 3 })
    );
    assert_eq!(
        batch[3].downcast_ref::<DamageDealt>(),
        Some(&DamageDealt { amount: 4 })
    );
    assert!(batch[1].is::<EffectApplied>() && !batch[1].is::<DamageDealt>());
}

#[test]
fn given_a_bus_below_capacity_when_events_commit_then_retained_and_committed_counts_agree_with_what_readers_see()
 {
    // Given
    let mut bus = bus_with_capacity(10);

    // When
    commit_damage(&mut bus, 0..4);

    // Then
    assert_eq!(bus.history_len(), 4);
    assert_eq!(bus.committed_len(), 4);
    assert_eq!(bus.reader().try_read().unwrap().len(), 4);
}
