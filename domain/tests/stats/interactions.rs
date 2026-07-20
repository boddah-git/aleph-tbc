use interfaces::domain::stat::StatDomain;
use crate::stats::{assertions::assert_stat, fixtures::*};

#[test]
fn same_modifier_id_can_be_used_by_different_combatants() {
    // Arrange
    let mut domain = domain();

    let alice = combatant_with_id(1);
    let bob = combatant_with_id(2);

    // Act
    add!(
        domain,
        alice,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    add!(
        domain,
        bob,
        MOD_A,
        &[DEFENSE],
        additive(20.0)
    );

    // Assert
    assert_stats!(&domain,
        &alice,
        ATTACK => BASE_ATK + 10.0,
        DEFENSE => BASE_DEF,
    );

    assert_stats!(&domain,
        &bob,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF + 20.0,
    );
}

#[test]
fn removing_modifier_from_one_combatant_does_not_affect_another() {
    // Arrange
    let mut domain = domain();

    let alice = combatant_with_id(1);
    let bob = combatant_with_id(2);

    add!(
        domain,
        alice,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    add!(
        domain,
        bob,
        MOD_A,
        &[ATTACK],
        additive(25.0)
    );

    // Act
    remove!(
        domain,
        alice,
        MOD_A
    );

    // Assert
    assert_stats!(&domain,
        &alice,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );

    assert_stats!(&domain,
        &bob,
        ATTACK => BASE_ATK + 25.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn stacking_one_modifier_does_not_change_other_modifiers() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    add!(
        domain,
        combatant,
        MOD_B,
        &[ATTACK],
        additive(5.0)
    );

    // Act
    add_stacks!(
        domain,
        combatant,
        MOD_A,
        2
    );

    // Assert
    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK + 30.0 + 5.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn removing_stacks_from_one_modifier_preserves_other_modifier() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    add_stacks!(
        domain,
        combatant,
        MOD_A,
        2
    );

    add!(
        domain,
        combatant,
        MOD_B,
        &[ATTACK],
        additive(5.0)
    );

    // Act
    remove_stacks!(
        domain,
        combatant,
        MOD_A,
        2
    );

    // Assert
    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK + 10.0 + 5.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn additive_and_multiplicative_modifiers_stack_together() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(20.0)
    );

    // Act
    add!(
        domain,
        combatant,
        MOD_B,
        &[ATTACK],
        multiplicative(1.5)
    );

    // Assert
    //
    // Expected value depends on CombatStat semantics.
    // If multiplicative modifiers are applied after additive modifiers:
    //
    // (100 + 20) * 1.5 = 180
    //
    // Update this expectation if CombatStats defines a different ordering.
    assert_stat(
        &domain,
        combatant.id(),
        ATTACK,
        (BASE_ATK+20.0)*1.5,
    );
}

#[test]
fn modifiers_on_different_stats_are_independent() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    // Act
    add!(
        domain,
        combatant,
        MOD_B,
        &[DEFENSE],
        additive(20.0)
    );

    // Assert
    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK + 10.0,
        DEFENSE => BASE_DEF + 20.0,
    );
}

#[test]
fn removing_multi_stat_modifier_preserves_single_stat_modifier() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK, DEFENSE],
        additive(10.0)
    );

    add!(
        domain,
        combatant,
        MOD_B,
        &[ATTACK],
        additive(5.0)
    );

    // Act
    remove!(
        domain,
        combatant,
        MOD_A
    );

    // Assert
    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK + 5.0,
        DEFENSE => BASE_DEF,
    );
}