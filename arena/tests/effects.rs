mod shared;

use crate::shared::fixtures::*;
use arena::{
    error::ArenaError,
    event::{EffectActivating, filters},
};
use event::{filter::EventFilter, interface::EventReader, model::EventRecord};

/// Alice and Bob get `COUNTER`, then Bob is damaged. Returns the triggers.
fn triggered(battle: &mut Battle) -> Vec<EventRecord> {
    let mut listener = battle.arena.listen(filters::triggers());
    battle
        .arena
        .consume_vital(battle.bob, battle.health, 10.0)
        .unwrap();
    listener.try_read().unwrap()
}

#[test]
fn a_matching_event_triggers_the_effect() {
    // Arrange
    let mut battle = battle();
    battle
        .arena
        .add_effect(battle.bob, caster(battle.bob), COUNTER)
        .unwrap();
    let records = triggered(&mut battle);

    // Act
    let ran = resolve(&mut battle, &records[0]);

    // Assert
    assert!(ran);
    assert_eq!(
        battle.arena.vital(battle.alice, battle.health).unwrap(),
        99.0
    );
}

#[test]
fn a_trigger_can_only_be_used_once() {
    let mut battle = battle();
    battle.arena.add_effect(battle.bob, None, COUNTER).unwrap();
    let records = triggered(&mut battle);

    assert!(resolve(&mut battle, &records[0]));
    assert!(!resolve(&mut battle, &records[0]));
}

#[test]
fn a_removed_effect_does_not_run() {
    let mut battle = battle();
    battle.arena.add_effect(battle.bob, None, COUNTER).unwrap();
    let records = triggered(&mut battle);
    battle
        .arena
        .remove_effect(battle.bob, None, COUNTER)
        .unwrap();

    assert!(!resolve(&mut battle, &records[0]));
}

#[test]
fn countereffect_stops_an_effect() {
    let mut battle = battle();
    battle.arena.add_effect(battle.bob, None, COUNTER).unwrap();
    battle
        .arena
        .add_effect(battle.alice, None, COUNTEREFFECT)
        .unwrap();
    let records = triggered(&mut battle);

    let ran = resolve(&mut battle, &records[0]);

    assert!(!ran);
    assert_eq!(
        battle.arena.vital(battle.alice, battle.health).unwrap(),
        100.0
    );
}

#[test]
fn an_effect_does_not_respond_to_itself() {
    let mut battle = battle();
    battle
        .arena
        .add_effect(battle.bob, None, COUNTEREFFECT)
        .unwrap();
    let outer = battle
        .arena
        .begin(EffectActivating {
            effect_id: COUNTER,
            target_id: battle.alice,
            source_id: None,
        })
        .unwrap();

    let action = battle
        .arena
        .begin_effect(&outer.responses()[0])
        .unwrap()
        .unwrap();

    assert!(action.responses().is_empty());
    battle.arena.end(action);
    battle.arena.end(outer);
}

#[test]
fn beginning_an_effect_from_another_event_is_an_error() {
    let mut battle = battle();
    let mut listener = battle.arena.listen(filters::vitals());
    battle
        .arena
        .consume_vital(battle.bob, battle.health, 10.0)
        .unwrap();
    let records = listener.try_read().unwrap();

    let result = battle.arena.begin_effect(&records[0]);

    assert!(matches!(result, Err(ArenaError::NotATrigger)));
}

#[test]
fn counters_answering_each_other_stop_at_the_trigger_limit() {
    // Arrange
    let mut battle = battle();
    battle
        .arena
        .add_effect(battle.alice, None, COUNTER)
        .unwrap();
    battle.arena.add_effect(battle.bob, None, COUNTER).unwrap();
    let mut listener = battle.arena.listen(filters::triggers());
    battle
        .arena
        .consume_vital(battle.bob, battle.health, 1.0)
        .unwrap();
    let mut reactions = 0;

    // Act
    loop {
        let records = listener.try_read().unwrap();
        if records.is_empty() {
            break;
        }
        for record in records {
            assert!(resolve(&mut battle, &record));
            reactions += 1;
        }
    }

    // Assert
    assert_eq!(reactions, MAX_TRIGGERS);
}

#[derive(Debug)]
struct ComboTriggered;

#[test]
fn a_listener_on_another_thread_sleeps_until_a_matching_event() {
    let Battle {
        mut arena,
        bob,
        health,
        ..
    } = battle();
    let mut listener = arena.listen(EventFilter::new().of::<ComboTriggered>());
    let waiting = std::thread::spawn(move || listener.read().unwrap().len());

    arena.consume_vital(bob, health, 1.0).unwrap();
    arena.emit(ComboTriggered).unwrap();

    assert_eq!(waiting.join().unwrap(), 1);
}

#[test]
fn effect_stacks_can_be_added_and_removed() {
    let Battle { mut arena, bob, .. } = battle();
    arena.add_effect(bob, None, COUNTER).unwrap();
    let mut listener = arena.listen(filters::effects());

    assert_eq!(arena.add_effect_stacks(bob, None, COUNTER, 2).unwrap(), 3);
    assert_eq!(
        arena.remove_effect_stacks(bob, None, COUNTER, 1).unwrap(),
        2
    );
    assert_eq!(
        arena.remove_effect_stacks(bob, None, COUNTER, 2).unwrap(),
        0
    );
    assert_eq!(arena.effect_stacks(bob, COUNTER, None), 0);
    assert_eq!(listener.try_read().unwrap().len(), 3);
}

#[test]
fn ticking_is_published() {
    let Battle { mut arena, .. } = battle();
    let mut listener = arena.listen(filters::effects());

    arena.tick_effects(None).unwrap();

    assert_eq!(listener.try_read().unwrap().len(), 1);
}
