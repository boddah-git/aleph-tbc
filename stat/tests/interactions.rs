use stat::interface::StatDomain;
mod shared;

use crate::shared::fixtures::*;

#[test]
fn same_modifier_id_can_be_used_by_different_combatants() {
    // Arrange
    let (mut domain, alice, bob) = setup();

    // Act
    add!(domain, alice, MOD_A, additive(10.0));
    add!(domain, bob, MOD_A, additive(20.0));

    // Assert
    assert!((domain.get(alice).unwrap() - (BASE + 10.0)).abs() < f64::EPSILON);
    assert!((domain.get(bob).unwrap() - (BASE + 20.0)).abs() < f64::EPSILON);
}

#[test]
fn removing_modifier_from_one_combatant_does_not_affect_another() {
    // Arrange
    let (mut domain, alice, bob) = setup();

    add!(domain, alice, MOD_A, additive(10.0));
    add!(domain, bob, MOD_A, additive(25.0));

    // Act
    remove!(domain, alice, MOD_A);

    // Assert
    let alice_value = domain.get(alice).unwrap();

    assert!((alice_value - BASE).abs() < f64::EPSILON);

    let bob_value = domain.get(bob).unwrap();

    assert!((bob_value - (BASE + 25.0)).abs() < f64::EPSILON);
}

#[test]
fn stacking_one_modifier_does_not_change_other_modifiers() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, additive(10.0));
    add!(domain, combatant, MOD_B, additive(5.0));

    // Act
    add_stacks!(domain, combatant, MOD_A, 2);

    // Assert
    let value = domain.get(combatant).unwrap();

    assert!((value - (BASE + 30.0 + 5.0)).abs() < f64::EPSILON);
}

#[test]
fn removing_stacks_from_one_modifier_preserves_other_modifier() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, additive(10.0));
    add_stacks!(domain, combatant, MOD_A, 2);
    add!(domain, combatant, MOD_B, additive(5.0));

    // Act
    remove_stacks!(domain, combatant, MOD_A, 2);

    // Assert
    let value = domain.get(combatant).unwrap();

    assert!((value - (BASE + 10.0 + 5.0)).abs() < f64::EPSILON);
}

#[test]
fn additive_and_multiplicative_modifiers_stack_together() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, additive(20.0));

    // Act
    add!(domain, combatant, MOD_B, multiplicative(1.5));

    // Assert
    let value = domain.get(combatant).unwrap();
    assert!((value - ((BASE + 20.0) * 1.5)).abs() < f64::EPSILON);
}
