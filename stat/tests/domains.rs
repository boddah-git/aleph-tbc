mod shared;

use aleph_core::testing::{TestCombatants, fake_combatant_id};
use shared::fixtures::*;
use stat::{
    domain::modifier::ModifierStatDomain, error::StatError, interface::StatDomain, model::Stat,
};

#[test]
fn same_modifier_id_is_independent_across_domains() {
    // Arrange
    let (mut attack, combatant, _) = setup();
    let mut defense = ModifierStatDomain::new([(combatant, Stat::new(50.0))]);
    add!(attack, combatant, MOD_A, additive(10.0));
    add!(defense, combatant, MOD_A, additive(5.0));

    // Act
    remove!(attack, combatant, MOD_A);

    // Assert
    assert_eq!(attack.get(combatant), Ok(BASE));
    assert_eq!(defense.get(combatant), Ok(55.0));
}

#[test]
fn every_operation_rejects_an_unknown_combatant() {
    // Arrange
    let (mut domain, _, _) = setup();
    let unknown = fake_combatant_id(98);
    let error = StatError::CombatantNotFound(unknown);

    // Act & Assert
    assert_eq!(domain.get(unknown), Err(error));
    assert_eq!(
        domain.add_modifier(unknown, MOD_A, additive(1.0)),
        Err(error)
    );
    assert_eq!(domain.add_stacks(unknown, MOD_A, 1), Err(error));
    assert_eq!(domain.remove_modifier(unknown, MOD_A), Err(error));
    assert_eq!(domain.remove_stacks(unknown, MOD_A, 1), Err(error));
}

#[test]
fn modified_value_stays_within_the_stat_bounds() {
    // Arrange
    let mut combatants = TestCombatants::new();
    let combatant = combatants.spawn();
    let chance = Stat::with_bounds(0.5, Some(0.0), Some(1.0));
    let mut domain = ModifierStatDomain::new([(combatant, chance)]);

    // Act
    add!(domain, combatant, MOD_A, additive(2.0));

    // Assert
    assert_eq!(domain.get(combatant), Ok(1.0));
}

#[test]
fn adding_zero_stacks_changes_nothing() {
    // Arrange
    let (mut domain, combatant, _) = setup();
    add!(domain, combatant, MOD_A, additive(10.0));

    // Act
    let stacks = domain.add_stacks(combatant, MOD_A, 0);

    // Assert
    assert_eq!(stacks, Ok(1));
    assert_eq!(domain.get(combatant), Ok(BASE + 10.0));
}
