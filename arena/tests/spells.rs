mod shared;

use crate::shared::fixtures::*;
use arena::{
    error::ArenaError,
    event::{Countered, SpellCasting, filters},
};
use event::{filter::EventFilter, interface::EventReader};
use vital::event::{VitalConsumed, VitalDepleted};

#[test]
fn a_spell_changes_the_arena_and_its_events_point_back_to_it() {
    // Arrange
    let mut battle = battle();
    let (alice, bob) = (battle.alice, battle.bob);
    let mut listener = battle.arena.listen(filters::vitals().of::<SpellCasting>());

    // Act
    let ran = Attack {
        damage: ATTACK_DAMAGE,
    }
    .cast(&mut battle, alice, bob);

    // Assert
    assert!(ran);
    assert_eq!(battle.arena.vital(bob, battle.health).unwrap(), 70.0);
    let records = listener.try_read().unwrap();
    assert!(records[0].is::<SpellCasting>());
    assert!(records[1].is::<VitalConsumed>());
    assert_eq!(records[1].cause(), Some(records[0].id()));
}

#[test]
fn counterspell_stops_a_spell_before_it_runs() {
    let mut battle = battle();
    let (alice, bob) = (battle.alice, battle.bob);
    battle.arena.add_effect(bob, None, COUNTERSPELL).unwrap();
    let mut listener = battle.arena.listen(filters::vitals().of::<Countered>());

    let ran = Attack {
        damage: ATTACK_DAMAGE,
    }
    .cast(&mut battle, alice, bob);

    assert!(!ran);
    assert_eq!(battle.arena.vital(bob, battle.health).unwrap(), 100.0);
    let records = listener.try_read().unwrap();
    assert_eq!(records.len(), 1);
    assert!(records[0].is::<Countered>());
}

#[test]
fn countering_the_counterspell_lets_the_spell_through() {
    let mut battle = battle();
    let (alice, bob) = (battle.alice, battle.bob);
    battle.arena.add_effect(bob, None, COUNTERSPELL).unwrap();
    battle.arena.add_effect(alice, None, COUNTEREFFECT).unwrap();

    let ran = Attack {
        damage: ATTACK_DAMAGE,
    }
    .cast(&mut battle, alice, bob);

    assert!(ran);
    assert_eq!(battle.arena.vital(bob, battle.health).unwrap(), 70.0);
}

#[test]
fn an_ended_action_can_no_longer_be_countered() {
    let mut battle = battle();
    let action = battle
        .arena
        .begin_spell(spell(battle.alice, battle.bob))
        .unwrap();
    let id = action.id();
    battle.arena.end(action);

    assert!(matches!(
        battle.arena.counter(id),
        Err(ArenaError::NotOpen(_))
    ));
}

#[test]
fn ending_an_outer_action_closes_the_ones_left_inside() {
    let mut battle = battle();
    let outer = battle.arena.begin(()).unwrap();
    let inner = battle.arena.begin(()).unwrap();
    let inner_id = inner.id();

    battle.arena.end(outer);

    assert!(matches!(
        battle.arena.counter(inner_id),
        Err(ArenaError::NotOpen(_))
    ));
}

#[test]
fn countering_twice_is_published_once() {
    let mut battle = battle();
    let action = battle.arena.begin(()).unwrap();
    let mut listener = battle.arena.listen(EventFilter::new().of::<Countered>());

    battle.arena.counter(action.id()).unwrap();
    battle.arena.counter(action.id()).unwrap();

    assert!(battle.arena.is_countered(&action));
    assert_eq!(listener.try_read().unwrap().len(), 1);
    battle.arena.end(action);
}

#[test]
fn draining_a_vital_reports_depletion_once() {
    let Battle {
        mut arena,
        bob,
        health,
        ..
    } = battle();
    let mut listener = arena.listen(filters::vitals().of::<SpellCasting>());

    arena.consume_vital(bob, health, 500.0).unwrap();
    arena.consume_vital(bob, health, 1.0).unwrap();

    let records = listener.try_read().unwrap();
    assert_eq!(records.len(), 2);
    assert!(records[1].is::<VitalDepleted>());
}

#[test]
fn unknown_ids_are_errors() {
    let Battle {
        mut arena, alice, ..
    } = battle();
    let stranger = aleph_core::testing::fake_combatant_id(99);

    assert!(matches!(
        arena.vital(alice, 9),
        Err(ArenaError::UnknownVital(9))
    ));
    assert!(matches!(
        arena.stat(alice, 9),
        Err(ArenaError::UnknownStat(9))
    ));
    assert!(matches!(
        arena.add_effect(stranger, None, COUNTER),
        Err(ArenaError::UnknownCombatant(_))
    ));
}
