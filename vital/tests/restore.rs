mod shared;
use vital::interface::VitalDomain;

use crate::shared::assertions::assert_vital;
use crate::shared::fixtures::setup;

#[test]
fn restores_partial_amount() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 50).unwrap();

    let restored = domain.restore(combatant, 20).unwrap();

    assert_eq!(restored, 70);
    assert_vital(&domain, combatant, 70);
}

#[test]
fn restores_from_zero() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 100).unwrap();

    let restored = domain.restore(combatant, 30).unwrap();

    assert_eq!(restored, 30);
    assert_vital(&domain, combatant, 30);
}

#[test]
fn restoring_to_exact_capacity() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 20).unwrap();

    let restored = domain.restore(combatant, 20).unwrap();

    assert_eq!(restored, 100);
    assert_vital(&domain, combatant, 100);
}

#[test]
fn restoring_past_capacity_clamps() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 80).unwrap();

    let restored = domain.restore(combatant, 200).unwrap();

    assert_eq!(100, restored);
    assert_vital(&domain, combatant, 100);
}

#[test]
fn restoring_zero_is_noop() {
    let (mut domain, combatant) = setup();

    let restored = domain.restore(combatant, 0).unwrap();

    assert_eq!(restored, 100);
    assert_vital(&domain, combatant, 100);
}

#[test]
fn repeated_restores_stop_at_capacity() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 80).unwrap();

    domain.restore(combatant, 10).unwrap();
    let restored = domain.restore(combatant, 50).unwrap();

    assert_eq!(restored, 80);
    assert_vital(&domain, combatant, 80);
}
