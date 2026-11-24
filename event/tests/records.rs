mod shared;

use std::any::TypeId;

use event::domain::EventDomain;
use event::error::EventError;
use event::interface::EventBus;
use shared::{Announcement, DamageDealt, EffectApplied, TurnEnded, acknowledge_next};

// ------------------------------------------------------------------ roots

#[test]
fn given_a_root_event_when_inspected_then_it_has_no_cause_is_its_own_root_and_has_depth_zero() {
    // Given
    let mut bus = EventDomain::new();
    let id = bus.emit(DamageDealt { amount: 1 });

    // When
    let record = bus.peek().unwrap();

    // Then
    assert_eq!(record.id(), id);
    assert_eq!(record.cause(), None);
    assert_eq!(record.root(), id);
    assert_eq!(record.depth(), 0);
}

#[test]
fn given_several_root_events_when_inspected_then_each_one_is_its_own_chain() {
    // Given
    let mut bus = EventDomain::new();
    let first = bus.emit(DamageDealt { amount: 1 });
    let second = bus.emit(DamageDealt { amount: 2 });

    // When / Then
    let record = bus.peek().unwrap();
    assert_eq!(
        (record.id(), record.root(), record.cause(), record.depth()),
        (first, first, None, 0)
    );
    acknowledge_next(&mut bus);
    let record = bus.peek().unwrap();
    assert_eq!(
        (record.id(), record.root(), record.cause(), record.depth()),
        (second, second, None, 0)
    );
}

// ----------------------------------------------------------- emit_child

#[test]
fn given_an_empty_bus_when_emitting_a_child_then_it_fails_and_queues_nothing() {
    // Given
    let mut bus = EventDomain::new();

    // When
    let result = bus.emit_child(DamageDealt { amount: 1 });

    // Then
    assert!(matches!(result, Err(EventError::NoEventInFlight)));
    assert_eq!(bus.pending_len(), 0);
    assert!(bus.peek().is_none());
}

#[test]
fn given_a_drained_bus_when_emitting_a_child_then_it_fails_because_nothing_is_in_flight_anymore() {
    // Given
    let mut bus = EventDomain::new();
    bus.emit(DamageDealt { amount: 1 });
    acknowledge_next(&mut bus);

    // When
    let result = bus.emit_child(DamageDealt { amount: 2 });

    // Then
    assert!(matches!(result, Err(EventError::NoEventInFlight)));
    assert_eq!(bus.pending_len(), 0);
}

#[test]
fn given_a_failed_child_emission_when_the_bus_is_used_afterwards_then_it_keeps_working_normally() {
    // Given
    let mut bus = EventDomain::new();
    assert!(bus.emit_child(TurnEnded).is_err());

    // When
    let first = bus.emit(DamageDealt { amount: 1 });
    let second = bus.emit(DamageDealt { amount: 2 });

    // Then
    assert!(first < second);
    assert_eq!(bus.pending_len(), 2);
}

#[test]
fn given_an_event_in_flight_when_emitting_a_child_then_the_child_records_its_cause_root_and_depth()
{
    // Given
    let mut bus = EventDomain::new();
    let root = bus.emit(DamageDealt { amount: 1 });

    // When
    let child = bus.emit_child(EffectApplied { amount: 2 }).unwrap();
    acknowledge_next(&mut bus);

    // Then
    let record = bus.peek().unwrap();
    assert_eq!(record.id(), child);
    assert_eq!(record.cause(), Some(root));
    assert_eq!(record.root(), root);
    assert_eq!(record.depth(), 1);
    assert!(record.is::<EffectApplied>());
}

#[test]
fn given_an_event_in_flight_when_emitting_a_child_then_the_in_flight_event_is_unchanged_and_the_child_queues_at_the_tail()
 {
    // Given
    let mut bus = EventDomain::new();
    let in_flight = bus.emit(DamageDealt { amount: 1 });
    let queued = bus.emit(DamageDealt { amount: 2 });

    // When
    let child = bus.emit_child(DamageDealt { amount: 3 }).unwrap();

    // Then
    assert_eq!(bus.peek().unwrap().id(), in_flight);
    assert_eq!(bus.pending_len(), 3);
    acknowledge_next(&mut bus);
    assert_eq!(bus.peek().unwrap().id(), queued);
    acknowledge_next(&mut bus);
    assert_eq!(bus.peek().unwrap().id(), child);
}

#[test]
fn given_a_chain_of_children_when_each_is_processed_then_depth_grows_by_one_and_the_root_never_changes()
 {
    // Given
    let mut bus = EventDomain::new();
    let root = bus.emit(DamageDealt { amount: 0 });
    let mut previous = root;

    for expected_depth in 1..=10u32 {
        // When
        let child = bus
            .emit_child(DamageDealt {
                amount: expected_depth,
            })
            .unwrap();
        acknowledge_next(&mut bus);

        // Then
        let record = bus.peek().unwrap();
        assert_eq!(record.id(), child);
        assert_eq!(record.cause(), Some(previous));
        assert_eq!(record.root(), root);
        assert_eq!(record.depth(), expected_depth);
        previous = child;
    }
}

#[test]
fn given_siblings_emitted_by_the_same_parent_when_inspected_then_they_share_cause_root_and_depth() {
    // Given
    let mut bus = EventDomain::new();
    let root = bus.emit(DamageDealt { amount: 0 });
    let left = bus.emit_child(EffectApplied { amount: 1 }).unwrap();
    let right = bus.emit_child(EffectApplied { amount: 2 }).unwrap();
    acknowledge_next(&mut bus);

    // When
    let first = bus.peek().unwrap().clone();
    acknowledge_next(&mut bus);
    let second = bus.peek().unwrap().clone();

    // Then
    assert_eq!((first.id(), second.id()), (left, right));
    assert_eq!((first.cause(), second.cause()), (Some(root), Some(root)));
    assert_eq!((first.root(), second.root()), (root, root));
    assert_eq!((first.depth(), second.depth()), (1, 1));
}

#[test]
fn given_two_interleaved_chains_when_their_children_are_emitted_then_each_child_keeps_its_own_root()
{
    // Given
    let mut bus = EventDomain::new();
    let root_a = bus.emit(DamageDealt { amount: 1 });
    let root_b = bus.emit(DamageDealt { amount: 2 });

    // When: A is in flight and spawns a child, then B is in flight and spawns a child
    let child_a = bus.emit_child(EffectApplied { amount: 10 }).unwrap();
    acknowledge_next(&mut bus);
    let child_b = bus.emit_child(EffectApplied { amount: 20 }).unwrap();
    acknowledge_next(&mut bus);

    // Then: the queue now holds child_a then child_b, each tied to its own root
    let record = bus.peek().unwrap().clone();
    assert_eq!(
        (record.id(), record.root(), record.cause()),
        (child_a, root_a, Some(root_a))
    );
    acknowledge_next(&mut bus);
    let record = bus.peek().unwrap();
    assert_eq!(
        (record.id(), record.root(), record.cause()),
        (child_b, root_b, Some(root_b))
    );
}

#[test]
fn given_roots_and_children_when_ids_are_collected_in_emission_order_then_they_are_unique_and_strictly_increasing()
 {
    // Given
    let mut bus = EventDomain::new();
    let mut ids = vec![bus.emit(TurnEnded)];

    // When
    ids.push(bus.emit_child(TurnEnded).unwrap());
    ids.push(bus.emit(TurnEnded));
    ids.push(bus.emit_child(TurnEnded).unwrap());

    // Then
    assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
}

// -------------------------------------------------------------- records

#[test]
fn given_a_record_when_it_is_cloned_then_the_clone_is_equivalent_and_outlives_the_acknowledgement()
{
    // Given
    let mut bus = EventDomain::new();
    bus.emit(Announcement("phase two".to_string()));
    let original = bus.peek().unwrap();
    let (id, event_type, cause, root, depth) = (
        original.id(),
        original.event_type(),
        original.cause(),
        original.root(),
        original.depth(),
    );

    // When
    let owned = bus.peek().cloned().unwrap();
    acknowledge_next(&mut bus);

    // Then
    assert_eq!(owned.id(), id);
    assert_eq!(owned.event_type(), event_type);
    assert_eq!(owned.cause(), cause);
    assert_eq!(owned.root(), root);
    assert_eq!(owned.depth(), depth);
    assert_eq!(
        owned.downcast_ref::<Announcement>(),
        Some(&Announcement("phase two".to_string()))
    );
}

#[test]
fn given_an_owned_copy_of_the_in_flight_record_when_children_are_emitted_then_the_bus_can_be_mutated_while_the_copy_is_used()
 {
    // Given
    let mut bus = EventDomain::new();
    let root = bus.emit(DamageDealt { amount: 7 });
    let in_flight = bus.peek().cloned().unwrap();

    // When: the consumer reads its copy while emitting children
    let amount = in_flight.downcast_ref::<DamageDealt>().unwrap().amount;
    let child = bus.emit_child(DamageDealt { amount: amount + 1 }).unwrap();
    bus.acknowledge(in_flight.id()).unwrap();

    // Then
    assert_eq!(in_flight.id(), root);
    assert_eq!(bus.peek().unwrap().id(), child);
    assert_eq!(
        bus.peek()
            .unwrap()
            .downcast_ref::<DamageDealt>()
            .unwrap()
            .amount,
        8
    );
}

#[test]
fn given_a_record_when_asking_for_its_event_type_then_it_is_the_type_id_of_the_emitted_struct() {
    // Given
    let mut bus = EventDomain::new();
    bus.emit(DamageDealt { amount: 1 });

    // When
    let event_type = bus.peek().unwrap().event_type();

    // Then
    assert_eq!(event_type, TypeId::of::<DamageDealt>());
    assert_ne!(event_type, TypeId::of::<EffectApplied>());
}

#[test]
fn given_a_record_when_formatted_for_debugging_then_it_produces_output() {
    // Given
    let mut bus = EventDomain::new();
    bus.emit(TurnEnded);

    // When
    let rendered = format!("{:?}", bus.peek().unwrap());

    // Then
    assert!(!rendered.is_empty());
}
