use interfaces::{
    domain::modifier::ModifierDomain,
    error::modifier_error::ModifierError,
};

use crate::modifier::fixtures::*;

#[test]
fn add_modifier_to_single_stat() {
    // Arrange
    let (mut domain, mut combatant) = setup();

    // Act
    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    // Assert
    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 10.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn add_modifier_to_multiple_stats() {
    // Arrange
    let (mut domain, mut combatant) = setup();
    // Act
    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK, DEFENSE],
        additive(10.0)
    );

    // Assert
    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 10.0,
        DEFENSE => BASE_DEF + 10.0,
    );
}

#[test]
fn multiple_modifiers_accumulate_on_same_stat() {
    // Arrange
    let (mut domain, mut combatant) = setup();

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
        &[ATTACK],
        additive(5.0)
    );

    // Assert
    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 15.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn same_modifier_can_affect_multiple_stats_simultaneously() {
    // Arrange
    let (mut domain, mut combatant) = setup();

    // Act
    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK, DEFENSE],
        additive(25.0)
    );

    // Assert
    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 25.0,
        DEFENSE => BASE_DEF + 25.0,
    );
}

#[test]
fn duplicate_identifier_returns_modifier_already_present() {
    // Arrange
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    // Act
    let result = domain.add_modifier(
        &mut combatant,
        MOD_A,
        &[DEFENSE],
        additive(50.0),
    );

    // Assert
    assert!(matches!(
        result,
        Err(ModifierError::ModifierAlreadyPresent(MOD_A))
    ));

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 10.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn different_identifiers_can_modify_same_stat() {
    // Arrange
    let (mut domain, mut combatant) = setup();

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
        &[ATTACK],
        additive(20.0)
    );

    // Assert
    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 30.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn empty_stat_list_returns_no_stats_for_modifier() {
    // Arrange
    let (mut domain, mut combatant) = setup();

    // Act
    let result = domain.add_modifier(
        &mut combatant,
        MOD_A,
        &[],
        additive(10.0),
    );

    // Assert
    assert!(matches!(
        result,
        Err(ModifierError::NoStatsForModifier())
    ));

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn failed_add_does_not_reserve_identifier() {
    // Arrange
    let (mut domain, mut combatant) = setup();

    let _ = domain.add_modifier(
        &mut combatant,
        MOD_A,
        &[],
        additive(10.0),
    );

    // Act
    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    // Assert
    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 10.0,
        DEFENSE => BASE_DEF,
    );
}