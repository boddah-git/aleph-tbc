use interfaces::
    domain::vital::VitalDomain
;

use crate::vital::fixtures::*;

#[test]
fn fresh_vital_is_not_depleted() {
    let (domain, combatant) = setup();

    assert!(!domain.is_depleted(combatant.id()).unwrap());
}

#[test]
fn consuming_to_zero_depletes_vital() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant.id(), 100).unwrap();

    assert!(domain.is_depleted(combatant.id()).unwrap());
}

#[test]
fn saturated_consume_depletes_vital() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant.id(), 500).unwrap();

    assert!(domain.is_depleted(combatant.id()).unwrap());
}

#[test]
fn restoring_after_depletion_clears_state() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant.id(), 100).unwrap();
    domain.restore(combatant.id(), 1).unwrap();

    assert!(!domain.is_depleted(combatant.id()).unwrap());
}

#[test]
fn setting_zero_marks_depleted() {
    let (mut domain, combatant) = setup();

    domain.set(combatant.id(), 0).unwrap();

    assert!(domain.is_depleted(combatant.id()).unwrap());
}