mod shared;
use crate::shared::fixtures::domain;
use vital::{error::VitalError, interface::VitalDomain};

use crate::shared::fixtures::setup;

#[test]
fn returns_current_value() {
    let (domain, combatant) = setup();

    assert_eq!(domain.get(combatant).unwrap().get(), 100);
}

#[test]
fn reflects_previous_mutations() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 40).unwrap();

    assert_eq!(domain.get(combatant).unwrap().get(), 60);
}

#[test]
fn invalid_combatant_returns_error() {
    let mut domain = domain();

    assert!(matches!(
        domain.get(98),
        Err(VitalError::CombatantNotFound(98))
    ));

    assert!(matches!(
        domain.consume(98, 10),
        Err(VitalError::CombatantNotFound(98))
    ));

    assert!(matches!(
        domain.restore(98, 10),
        Err(VitalError::CombatantNotFound(98))
    ));

    assert!(matches!(
        domain.set(98, 10),
        Err(VitalError::CombatantNotFound(98))
    ));

    assert!(matches!(
        domain.is_depleted(98),
        Err(VitalError::CombatantNotFound(98))
    ));
}
