use interfaces::{
    domain::vital::VitalDomain,
    error::vital_error::VitalError,
};

use crate::vital::fixtures::*;

#[test]
fn fresh_vital_is_not_depleted() {
    let (domain, combatant) = setup();

    assert!(!domain.is_depleted(&combatant).unwrap());
}

#[test]
fn consuming_to_zero_depletes_vital() {
    let (domain, mut combatant) = setup();

    domain.consume(&mut combatant, 100.0).unwrap();

    assert!(domain.is_depleted(&combatant).unwrap());
}

#[test]
fn saturated_consume_depletes_vital() {
    let (domain, mut combatant) = setup();

    domain.consume(&mut combatant, 500.0).unwrap();

    assert!(domain.is_depleted(&combatant).unwrap());
}

#[test]
fn restoring_after_depletion_clears_state() {
    let (domain, mut combatant) = setup();

    domain.consume(&mut combatant, 100.0).unwrap();
    domain.restore(&mut combatant, 1.0).unwrap();

    assert!(!domain.is_depleted(&combatant).unwrap());
}

#[test]
fn setting_zero_marks_depleted() {
    let (domain, mut combatant) = setup();

    domain.set(&mut combatant, 0.0).unwrap();

    assert!(domain.is_depleted(&combatant).unwrap());
}

#[test]
fn invalid_vital_returns_error() {
    let combatant = combatant();
    let domain = domain(1);

    assert!(matches!(
        domain.is_depleted(&combatant),
        Err(VitalError::VitalNotFound(1))
    ));
}