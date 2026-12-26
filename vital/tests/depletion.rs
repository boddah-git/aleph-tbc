mod shared;

use vital::interface::VitalDomain;

use crate::shared::fixtures::setup;

#[test]
fn fresh_vital_is_not_depleted() {
    let (domain, combatant) = setup();

    assert!(!domain.is_depleted(combatant).unwrap());
}

#[test]
fn consuming_to_zero_depletes_vital() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 100.0).unwrap();

    assert!(domain.is_depleted(combatant).unwrap());
}

#[test]
fn saturated_consume_depletes_vital() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 500.0).unwrap();

    assert!(domain.is_depleted(combatant).unwrap());
}

#[test]
fn restoring_after_depletion_clears_state() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 100.0).unwrap();
    domain.restore(combatant, 1.0).unwrap();

    assert!(!domain.is_depleted(combatant).unwrap());
}

#[test]
fn setting_zero_marks_depleted() {
    let (mut domain, combatant) = setup();

    domain.set(combatant, 0.0).unwrap();

    assert!(domain.is_depleted(combatant).unwrap());
}
