mod shared;

use shared::fixtures::setup;
use vital::{domain::capped::vital::CappedVital, error::VitalError, interface::VitalDomain};

#[test]
fn float_residue_does_not_keep_a_vital_alive() {
    let (mut domain, combatant) = setup();
    domain.set(combatant, 1.0).unwrap();

    for _ in 0..10 {
        domain.consume(combatant, 0.1).unwrap();
    }

    assert!(domain.is_depleted(combatant).unwrap());
}

#[test]
fn invalid_amounts_are_rejected_and_change_nothing() {
    let (mut domain, combatant) = setup();

    for value in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(matches!(
            domain.set(combatant, value),
            Err(VitalError::InvalidValue)
        ));
        assert!(matches!(
            domain.consume(combatant, value),
            Err(VitalError::InvalidValue)
        ));
        assert!(matches!(
            domain.restore(combatant, value),
            Err(VitalError::InvalidValue)
        ));
    }
    assert_eq!(domain.get(combatant).unwrap(), 100.0);
}

#[test]
fn a_negative_or_nan_maximum_becomes_zero() {
    for max in [-5.0, f64::NAN] {
        let mut vital = CappedVital::new(max);
        assert_eq!(vital.add(10.0), 0.0);
    }
}
