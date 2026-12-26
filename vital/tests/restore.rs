mod shared;
use vital::interface::VitalDomain;

use crate::shared::fixtures::setup;

#[test]
fn restores_partial_amount() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 50.0).unwrap();

    let restored = domain.restore(combatant, 20.0).unwrap();

    assert!(restored == 70.0);
    assert!(domain.get(combatant).unwrap() == 70.0);
}

#[test]
fn restores_from_zero() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 100.0).unwrap();

    let restored = domain.restore(combatant, 30.0).unwrap();

    assert!(restored == 30.0);
    assert!(domain.get(combatant).unwrap() == 30.0);
}

#[test]
fn restoring_to_exact_capacity() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 20.0).unwrap();

    let restored = domain.restore(combatant, 20.0).unwrap();

    assert!(restored == 100.0);
    assert!(domain.get(combatant).unwrap() == 100.0);
}

#[test]
fn restoring_past_capacity_clamps() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 80.0).unwrap();

    let restored = domain.restore(combatant, 200.0).unwrap();

    assert!(restored == 100.0);
    assert!(domain.get(combatant).unwrap() == 100.0);
}

#[test]
fn restoring_zero_is_noop() {
    let (mut domain, combatant) = setup();

    let restored = domain.restore(combatant, 0.0).unwrap();

    assert!(restored == 100.0);
    assert!(domain.get(combatant).unwrap() == 100.0);
}

#[test]
fn repeated_restores_stop_at_capacity() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 80.0).unwrap();

    domain.restore(combatant, 10.0).unwrap();
    let restored = domain.restore(combatant, 50.0).unwrap();

    assert!(restored == 80.0);
    assert!(domain.get(combatant).unwrap() == 80.0);
}
