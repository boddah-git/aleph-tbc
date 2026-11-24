//! Contract: events are delivered one at a time, in emission order, and an event only
//! leaves the queue once it is acknowledged with its own id.

mod shared;

use std::error::Error;

use event::domain::EventDomain;
use event::error::EventError;
use event::interface::{EventBus, EventResult};
use shared::{Announcement, DamageDealt, EffectApplied, TurnEnded, acknowledge_next};

fn amount_in_flight(bus: &EventDomain) -> u32 {
    bus.peek()
        .expect("an event should be in flight")
        .downcast_ref::<DamageDealt>()
        .expect("expected a DamageDealt")
        .amount
}

// ---------------------------------------------------------------- delivery

#[test]
fn given_an_empty_bus_when_peeking_then_nothing_is_in_flight() {
    // Given
    let bus = EventDomain::new();

    // When
    let in_flight = bus.peek();

    // Then
    assert!(in_flight.is_none());
}

#[test]
fn given_emitted_events_when_peeking_then_the_oldest_one_is_in_flight() {
    // Given
    let mut bus = EventDomain::new();
    bus.emit(DamageDealt { amount: 1 });
    bus.emit(DamageDealt { amount: 2 });
    bus.emit(DamageDealt { amount: 3 });

    // When / Then
    assert_eq!(amount_in_flight(&bus), 1);
}

#[test]
fn given_an_emitted_event_when_peeking_then_the_returned_id_is_the_one_emit_handed_out() {
    // Given
    let mut bus = EventDomain::new();
    let emitted = bus.emit(DamageDealt { amount: 1 });

    // When
    let delivered = bus.peek().unwrap().id();

    // Then
    assert_eq!(delivered, emitted);
}

#[test]
fn given_several_events_when_acknowledging_each_in_turn_then_they_are_delivered_in_emission_order()
{
    // Given
    let mut bus = EventDomain::new();
    for amount in [10, 20, 30, 40] {
        bus.emit(DamageDealt { amount });
    }

    // When
    let mut delivered = vec![];
    while bus.peek().is_some() {
        delivered.push(amount_in_flight(&bus));
        acknowledge_next(&mut bus);
    }

    // Then
    assert_eq!(delivered, [10, 20, 30, 40]);
}

#[test]
fn given_an_event_in_flight_when_peeking_repeatedly_then_the_same_event_is_returned_and_nothing_is_consumed()
 {
    // Given
    let mut bus = EventDomain::new();
    bus.emit(DamageDealt { amount: 1 });
    bus.emit(DamageDealt { amount: 2 });
    let first_peek = bus.peek().unwrap().id();

    // When
    let second_peek = bus.peek().unwrap().id();
    let third_peek = bus.peek().unwrap().id();

    // Then
    assert_eq!(first_peek, second_peek);
    assert_eq!(second_peek, third_peek);
    assert_eq!(bus.pending_len(), 2);
    assert_eq!(bus.history_len(), 0);
}

#[test]
fn given_an_event_in_flight_when_it_is_not_acknowledged_then_the_next_event_is_never_delivered() {
    // Given
    let mut bus = EventDomain::new();
    bus.emit(DamageDealt { amount: 1 });
    bus.emit(DamageDealt { amount: 2 });

    // When: processing keeps asking without ever acknowledging
    let seen: Vec<u32> = (0..5).map(|_| amount_in_flight(&bus)).collect();

    // Then
    assert_eq!(seen, [1, 1, 1, 1, 1]);
}

#[test]
fn given_an_event_in_flight_when_more_events_are_emitted_then_they_queue_behind_the_pending_ones() {
    // Given
    let mut bus = EventDomain::new();
    bus.emit(DamageDealt { amount: 1 });
    bus.emit(DamageDealt { amount: 2 });

    // When
    bus.emit(DamageDealt { amount: 3 });

    // Then
    assert_eq!(amount_in_flight(&bus), 1);
    acknowledge_next(&mut bus);
    assert_eq!(amount_in_flight(&bus), 2);
    acknowledge_next(&mut bus);
    assert_eq!(amount_in_flight(&bus), 3);
}

#[test]
fn given_a_drained_bus_when_a_new_event_is_emitted_then_it_is_delivered_with_a_later_id() {
    // Given
    let mut bus = EventDomain::new();
    let before = bus.emit(DamageDealt { amount: 1 });
    acknowledge_next(&mut bus);
    assert!(bus.peek().is_none());

    // When
    let after = bus.emit(DamageDealt { amount: 2 });

    // Then
    assert!(after > before);
    assert_eq!(bus.peek().unwrap().id(), after);
    assert_eq!(amount_in_flight(&bus), 2);
}

#[test]
fn given_many_emits_when_ids_are_collected_then_they_are_unique_and_strictly_increasing() {
    // Given
    let mut bus = EventDomain::new();

    // When
    let ids: Vec<_> = (0..100)
        .map(|amount| bus.emit(DamageDealt { amount }))
        .collect();

    // Then
    assert!(ids.windows(2).all(|pair| pair[0] < pair[1]));
}

// ------------------------------------------------------------ acknowledgement

#[test]
fn given_an_event_in_flight_when_acknowledged_with_its_id_then_it_succeeds_and_the_next_event_is_in_flight()
 {
    // Given
    let mut bus = EventDomain::new();
    let first = bus.emit(DamageDealt { amount: 1 });
    bus.emit(DamageDealt { amount: 2 });

    // When
    let result = bus.acknowledge(first);

    // Then
    assert!(result.is_ok());
    assert_eq!(amount_in_flight(&bus), 2);
    assert_eq!(bus.pending_len(), 1);
    assert_eq!(bus.history_len(), 1);
}

#[test]
fn given_the_last_event_when_acknowledged_then_nothing_is_in_flight_anymore() {
    // Given
    let mut bus = EventDomain::new();
    let only = bus.emit(DamageDealt { amount: 1 });

    // When
    bus.acknowledge(only).unwrap();

    // Then
    assert!(bus.peek().is_none());
    assert_eq!(bus.pending_len(), 0);
}

#[test]
fn given_an_empty_bus_when_acknowledging_then_it_fails_with_no_event_in_flight() {
    // Given
    let mut bus = EventDomain::new();

    // When
    let result = bus.acknowledge(0);

    // Then
    assert!(matches!(result, Err(EventError::NoEventInFlight)));
}

#[test]
fn given_a_pending_event_that_is_not_in_flight_when_acknowledging_it_then_it_is_rejected_and_nothing_changes()
 {
    // Given
    let mut bus = EventDomain::new();
    let in_flight = bus.emit(DamageDealt { amount: 1 });
    let queued = bus.emit(DamageDealt { amount: 2 });

    // When
    let result = bus.acknowledge(queued);

    // Then
    assert!(matches!(result, Err(EventError::UnexpectedEventId)));
    assert_eq!(bus.peek().unwrap().id(), in_flight);
    assert_eq!(bus.pending_len(), 2);
    assert_eq!(bus.history_len(), 0);
    assert_eq!(bus.committed_len(), 0);
}

#[test]
fn given_an_unknown_id_when_acknowledging_then_it_is_rejected() {
    // Given
    let mut bus = EventDomain::new();
    let in_flight = bus.emit(DamageDealt { amount: 1 });

    // When
    let result = bus.acknowledge(u64::MAX);

    // Then
    assert!(matches!(result, Err(EventError::UnexpectedEventId)));
    assert_eq!(bus.peek().unwrap().id(), in_flight);
}

#[test]
fn given_an_acknowledged_event_when_acknowledging_it_again_while_others_are_pending_then_it_is_rejected_and_commits_nothing()
 {
    // Given
    let mut bus = EventDomain::new();
    let first = bus.emit(DamageDealt { amount: 1 });
    bus.emit(DamageDealt { amount: 2 });
    bus.acknowledge(first).unwrap();

    // When
    let result = bus.acknowledge(first);

    // Then
    assert!(matches!(result, Err(EventError::UnexpectedEventId)));
    assert_eq!(bus.history_len(), 1);
    assert_eq!(bus.committed_len(), 1);
    assert_eq!(amount_in_flight(&bus), 2);
}

#[test]
fn given_an_acknowledged_event_when_acknowledging_it_again_on_a_drained_bus_then_it_fails_with_no_event_in_flight()
 {
    // Given
    let mut bus = EventDomain::new();
    let only = bus.emit(DamageDealt { amount: 1 });
    bus.acknowledge(only).unwrap();

    // When
    let result = bus.acknowledge(only);

    // Then
    assert!(matches!(result, Err(EventError::NoEventInFlight)));
    assert_eq!(bus.committed_len(), 1);
}

#[test]
fn given_a_rejected_acknowledgement_when_acknowledging_with_the_right_id_then_it_still_succeeds() {
    // Given
    let mut bus = EventDomain::new();
    let first = bus.emit(DamageDealt { amount: 1 });
    let second = bus.emit(DamageDealt { amount: 2 });
    assert!(bus.acknowledge(second).is_err());

    // When
    let result = bus.acknowledge(first);

    // Then
    assert!(result.is_ok());
    assert_eq!(bus.peek().unwrap().id(), second);
}

#[test]
fn given_a_failed_processing_attempt_when_the_event_is_never_acknowledged_then_it_stays_pending_and_uncommitted()
 {
    // Given
    let mut bus = EventDomain::new();
    let id = bus.emit(DamageDealt { amount: 1 });
    bus.emit(DamageDealt { amount: 2 });

    // When: the consumer fails and just comes back for the same event later
    let retried = bus.peek().unwrap().id();

    // Then
    assert_eq!(retried, id);
    assert_eq!(bus.pending_len(), 2);
    assert_eq!(bus.history_len(), 0);
    assert_eq!(bus.committed_len(), 0);
}

// ------------------------------------------------------- heterogeneous events

#[test]
fn given_events_of_different_types_when_delivered_then_each_keeps_its_own_type_and_payload() {
    // Given
    let mut bus = EventDomain::new();
    bus.emit(DamageDealt { amount: 5 });
    bus.emit(TurnEnded);
    bus.emit(Announcement("boss enraged".to_string()));
    bus.emit(EffectApplied { amount: 9 });

    // When / Then
    let record = bus.peek().unwrap();
    assert!(record.is::<DamageDealt>());
    assert_eq!(
        record.downcast_ref::<DamageDealt>(),
        Some(&DamageDealt { amount: 5 })
    );
    acknowledge_next(&mut bus);

    let record = bus.peek().unwrap();
    assert!(record.is::<TurnEnded>());
    assert_eq!(record.downcast_ref::<TurnEnded>(), Some(&TurnEnded));
    acknowledge_next(&mut bus);

    let record = bus.peek().unwrap();
    assert!(record.is::<Announcement>());
    assert_eq!(
        record.downcast_ref::<Announcement>(),
        Some(&Announcement("boss enraged".to_string()))
    );
    acknowledge_next(&mut bus);

    let record = bus.peek().unwrap();
    assert!(record.is::<EffectApplied>());
    assert_eq!(
        record.downcast_ref::<EffectApplied>(),
        Some(&EffectApplied { amount: 9 })
    );
}

#[test]
fn given_two_event_types_with_the_same_shape_when_delivered_then_they_are_not_confused() {
    // Given
    let mut bus = EventDomain::new();
    bus.emit(DamageDealt { amount: 5 });

    // When
    let record = bus.peek().unwrap();

    // Then
    assert!(record.is::<DamageDealt>());
    assert!(!record.is::<EffectApplied>());
    assert!(record.downcast_ref::<EffectApplied>().is_none());
}

#[test]
fn given_an_event_when_asking_for_the_wrong_type_then_it_is_neither_matched_nor_downcast() {
    // Given
    let mut bus = EventDomain::new();
    bus.emit(TurnEnded);

    // When
    let record = bus.peek().unwrap();

    // Then
    assert!(!record.is::<DamageDealt>());
    assert!(record.downcast_ref::<DamageDealt>().is_none());
    assert!(!record.is::<String>());
}

#[test]
fn given_two_events_of_the_same_type_when_delivered_then_they_share_an_event_type() {
    // Given
    let mut bus = EventDomain::new();
    bus.emit(DamageDealt { amount: 1 });
    bus.emit(DamageDealt { amount: 2 });
    bus.emit(TurnEnded);

    // When
    let first_type = bus.peek().unwrap().event_type();
    acknowledge_next(&mut bus);
    let second_type = bus.peek().unwrap().event_type();
    acknowledge_next(&mut bus);
    let third_type = bus.peek().unwrap().event_type();

    // Then
    assert_eq!(first_type, second_type);
    assert_ne!(first_type, third_type);
}

// ----------------------------------------------------------- trait-level contract

fn deliver_all<B: EventBus>(bus: &mut B, amounts: &[u32]) -> Vec<u32> {
    for &amount in amounts {
        bus.emit(DamageDealt { amount });
    }
    let mut delivered = vec![];
    while let Some(record) = bus.peek() {
        delivered.push(record.downcast_ref::<DamageDealt>().unwrap().amount);
        let id = record.id();
        bus.acknowledge(id).unwrap();
    }
    delivered
}

#[test]
fn given_any_event_bus_when_used_through_the_trait_then_it_honours_fifo_delivery() {
    // Given
    let mut bus = EventDomain::new();

    // When
    let delivered = deliver_all(&mut bus, &[3, 1, 2]);

    // Then
    assert_eq!(delivered, [3, 1, 2]);
}

#[test]
fn given_a_failed_acknowledgement_when_propagated_with_the_question_mark_then_it_converts_into_a_boxed_error()
 {
    // Given
    fn acknowledge_nothing(bus: &mut EventDomain) -> Result<(), Box<dyn Error>> {
        bus.acknowledge(0)?;
        Ok(())
    }
    let mut bus = EventDomain::new();

    // When
    let result = acknowledge_nothing(&mut bus);

    // Then
    assert_eq!(
        result.unwrap_err().to_string(),
        "There is no event in flight"
    );
}

#[test]
fn given_an_acknowledgement_when_its_result_is_typed_as_event_result_then_the_alias_matches() {
    // Given
    let mut bus = EventDomain::new();
    let id = bus.emit(TurnEnded);

    // When
    let result: EventResult<()> = bus.acknowledge(id);

    // Then
    assert!(result.is_ok());
}
