use interfaces::domain::vital::VitalDomain;
use interfaces::error::vital_error::VitalError;

use crate::vital::fixtures::*;

#[test]
fn returns_current_value() {
    let (domain, combatant) = setup();

    assert_eq!(domain.get(&combatant).unwrap(), 100.0);
}

#[test]
fn reflects_previous_mutations() {
    let (domain, mut combatant) = setup();

    domain.consume(&mut combatant, 40.0).unwrap();

    assert_eq!(domain.get(&combatant).unwrap(), 60.0);
}

#[test]
fn invalid_vital_returns_error() {
    let combatant = combatant();
    let domain = domain(1);

    assert!(matches!(
        domain.get(&combatant),
        Err(VitalError::VitalNotFound(1))
    ));
}