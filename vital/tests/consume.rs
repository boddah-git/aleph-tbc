mod shared;
use vital::interface::VitalDomain;

use crate::shared::fixtures::setup;

#[test]
fn consumes_partial_amount() {
    let (mut domain, combatant) = setup();

    let remaining = domain.consume(combatant, 25.0).unwrap();

    assert!(remaining == 75.0);
    assert!(domain.get(combatant).unwrap() == 75.0);
}

#[test]
fn consumes_entire_vital() {
    let (mut domain, combatant) = setup();

    let remaining = domain.consume(combatant, 100.0).unwrap();

    assert!(remaining == 0.0);
    assert!(domain.get(combatant).unwrap() == 0.0);
}

#[test]
fn consuming_more_than_available_saturates() {
    let (mut domain, combatant) = setup();

    let remaining = domain.consume(combatant, 500.0).unwrap();

    assert!(remaining == 0.0);
    assert!(domain.get(combatant).unwrap() == 0.0);
}

#[test]
fn consuming_zero_is_noop() {
    let (mut domain, combatant) = setup();

    let remaining = domain.consume(combatant, 0.0).unwrap();

    assert!(remaining == 100.0);
    assert!(domain.get(combatant).unwrap() == 100.0);
}

#[test]
fn repeated_consumes_accumulate() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 10.0).unwrap();
    let remaining = domain.consume(combatant, 15.0).unwrap();

    assert!(remaining == 75.0);
    assert!(domain.get(combatant).unwrap() == 75.0);
}
