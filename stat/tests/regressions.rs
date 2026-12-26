mod shared;

use shared::fixtures::*;
use stat::{
    domain::modifier::id::RpgStatId,
    error::StatError,
    interface::StatDomain,
    model::modifier::{ModifierDefinition, ModifierType},
};

#[test]
fn removing_a_zero_multiplier_restores_the_stat() {
    let (mut domain, combatant, _) = setup();

    domain
        .add_modifier(combatant, MOD_A, &[ATTACK], multiplicative(0.0))
        .unwrap();
    assert_eq!(domain.get_stat(combatant, ATTACK), Ok(0.0));

    domain.remove_modifier(combatant, MOD_A).unwrap();
    assert_eq!(domain.get_stat(combatant, ATTACK), Ok(BASE_ATK));
}

#[test]
fn an_unknown_stat_errors_without_applying_anything() {
    let (mut domain, combatant, _) = setup();
    let unknown = RpgStatId::Proficiency(9);

    let result = domain.add_modifier(combatant, MOD_A, &[ATTACK, unknown], additive(5.0));

    assert_eq!(result, Err(StatError::StatNotFound));
    assert_eq!(domain.get_stat(combatant, ATTACK), Ok(BASE_ATK));
    assert_eq!(
        domain.get_stat(combatant, unknown),
        Err(StatError::StatNotFound)
    );
}

#[test]
fn non_finite_modifiers_are_rejected() {
    let (mut domain, combatant, _) = setup();

    for value in [f64::NAN, f64::INFINITY] {
        let definition = ModifierDefinition::builder(ModifierType::Additive(value)).build();
        let result = domain.add_modifier(combatant, MOD_A, &[ATTACK], definition);
        assert_eq!(result, Err(StatError::InvalidValue));
    }
}
