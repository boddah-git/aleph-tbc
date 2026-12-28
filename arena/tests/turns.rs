mod shared;

use crate::shared::fixtures::*;
use arena::event::filters;
use event::interface::EventReader;
use stat::interface::RemovalResult;
use turn::event::TurnAdvanced;

#[test]
fn turns_advance_in_speed_order_and_are_published() {
    let Battle {
        mut arena,
        alice,
        bob,
        ..
    } = battle();
    let mut listener = arena.listen(event::filter::EventFilter::new().of::<TurnAdvanced>());

    assert_eq!(arena.current_turn().unwrap(), alice);
    assert_eq!(arena.next_turn().unwrap(), bob);
    assert_eq!(listener.try_read().unwrap().len(), 1);
}

#[test]
fn a_speed_change_applies_to_the_next_round() {
    let Battle {
        mut arena,
        bob,
        speed,
        ..
    } = battle();
    arena.add_modifier(bob, speed, 1, additive(50.0)).unwrap();
    arena.next_turn().unwrap();

    assert_eq!(arena.next_turn().unwrap(), bob);
    assert_eq!(arena.stat(bob, speed).unwrap(), 60.0);
}

#[test]
fn every_modifier_change_is_published() {
    let Battle {
        mut arena,
        bob,
        speed,
        ..
    } = battle();
    let mut listener = arena.listen(filters::stats());

    arena.add_modifier(bob, speed, 1, additive(1.0)).unwrap();
    arena.add_modifier_stacks(bob, speed, 1, 2).unwrap();
    let partial = arena.remove_modifier_stacks(bob, speed, 1, 1).unwrap();
    let rest = arena.remove_modifier_stacks(bob, speed, 1, 2).unwrap();
    arena.add_modifier(bob, speed, 1, additive(1.0)).unwrap();
    arena.remove_modifier(bob, speed, 1).unwrap();

    assert_eq!(partial, RemovalResult::StillPresent(2));
    assert_eq!(rest, RemovalResult::Removed);
    assert_eq!(listener.try_read().unwrap().len(), 6);
    assert_eq!(arena.stat(bob, speed).unwrap(), 10.0);
}

#[test]
fn healing_and_setting_a_vital_work() {
    let Battle {
        mut arena,
        bob,
        health,
        ..
    } = battle();
    let mut listener = arena.listen(filters::vitals());

    arena.set_vital(bob, health, 50.0).unwrap();
    arena.restore_vital(bob, health, 10.0).unwrap();
    arena.set_vital(bob, health, 60.0).unwrap();

    assert_eq!(arena.vital(bob, health).unwrap(), 60.0);
    assert_eq!(listener.try_read().unwrap().len(), 2);
}
