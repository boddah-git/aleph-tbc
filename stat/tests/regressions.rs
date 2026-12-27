mod shared;

use shared::fixtures::*;
use stat::{
    error::StatError,
    interface::StatDomain,
    model::modifier::{ModifierDefinition, ModifierType},
};

#[test]
fn removing_a_zero_multiplier_restores_the_stat() {
    let (mut domain, combatant, _) = setup();

    domain
        .add_modifier(combatant, MOD_A, multiplicative(0.0))
        .unwrap();
    assert_eq!(domain.get(combatant), Ok(0.0));

    domain.remove_modifier(combatant, MOD_A).unwrap();
    assert_eq!(domain.get(combatant), Ok(BASE));
}

#[test]
fn non_finite_modifiers_are_rejected() {
    let (mut domain, combatant, _) = setup();

    for value in [f64::NAN, f64::INFINITY] {
        let definition = ModifierDefinition::builder(ModifierType::Additive(value)).build();
        let result = domain.add_modifier(combatant, MOD_A, definition);
        assert_eq!(result, Err(StatError::InvalidValue));
    }
}
