use crate::modifier::fixtures::*;

use interfaces::domain::modifier::{
    ModifierDomain,
    RemovalAmount,
    ModifierScope,
};

#[test]
fn additive_stacks_scale_linearly() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(7.0, 3)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + (7.0 * 3.0),
    );
}

#[test]
fn multiplicative_stacks_scale_exponentially() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        multiplicative_stacks(1.5, 3)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK * 1.5 * 1.5 * 1.5,
    );
}

#[test]
fn removing_one_stack_updates_additive_value() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(10.0, 4)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(1)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + (10.0 * 3.0),
    );
}

#[test]
fn removing_multiple_stacks_updates_additive_value() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(10.0, 5)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(3)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + (10.0 * 2.0),
    );
}

#[test]
fn removing_one_stack_updates_multiplicative_value() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        multiplicative_stacks(2.0, 3)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(1)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK * 2.0 * 2.0,
    );
}

#[test]
fn removing_all_stacks_restores_base_value() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(8.0, 4)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(4)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
    );
}

#[test]
fn removing_more_than_available_clamps_to_zero() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(10.0, 2)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(99)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
    );
}

#[test]
fn additive_and_multiplicative_stacks_compose() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(10.0, 2)
    );

    add!(
        domain,
        &mut combatant,
        MOD_B,
        ATTACK,
        multiplicative_stacks(2.0, 2)
    );

    assert_stats!(
        &combatant,
        ATTACK => (BASE_ATK + (10.0 * 2.0)) * 2.0 * 2.0,
    );
}

#[test]
fn removing_only_additive_modifier_keeps_multiplicative_modifier() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive(10.0)
    );

    add!(
        domain,
        &mut combatant,
        MOD_B,
        ATTACK,
        multiplicative(2.0)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK * 2.0,
    );
}

#[test]
fn removing_only_multiplicative_modifier_keeps_additive_modifier() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive(15.0)
    );

    add!(
        domain,
        &mut combatant,
        MOD_B,
        ATTACK,
        multiplicative(2.0)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_B,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 15.0,
    );
}