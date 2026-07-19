use interfaces::
    domain::vital::VitalDomain
;

use crate::vital::{
    assertions::*,
    fixtures::*,
};

#[test]
fn consumes_partial_amount() {
    let (mut domain, combatant) = setup();

    let remaining = domain.consume(combatant.id(), 25).unwrap();

    assert_eq!(remaining, 75);
    assert_vital(&domain, &combatant, 75);
}

#[test]
fn consumes_entire_vital() {
    let (mut domain, combatant) = setup();

    let remaining = domain.consume(combatant.id(), 100).unwrap();

    assert_eq!(remaining, 0);
    assert_vital(&domain, &combatant, 0);
}

#[test]
fn consuming_more_than_available_saturates() {
    let (mut domain, combatant) = setup();

    let remaining = domain.consume(combatant.id(), 500).unwrap();

    assert_eq!(remaining, 0);
    assert_vital(&domain, &combatant, 0);
}

#[test]
fn consuming_zero_is_noop() {
    let (mut domain, combatant) = setup();

    let remaining = domain.consume(combatant.id(), 0).unwrap();

    assert_eq!(remaining, 100);
    assert_vital(&domain, &combatant, 100);
}

#[test]
fn repeated_consumes_accumulate() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant.id(), 10).unwrap();
    let remaining = domain.consume(combatant.id(), 15).unwrap();

    assert_eq!(remaining, 75);
    assert_vital(&domain, &combatant, 75);
}
