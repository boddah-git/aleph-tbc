use crate::modifier::fixtures::*;

use interfaces::domain::modifier::{
    ModifierDomain,
    RemovalAmount,
    ModifierScope,
};

#[test]
fn remove_all_from_single_stat() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive(10.0)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn remove_all_from_multiple_stats() {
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
        MOD_A,
        DEFENSE,
        additive(20.0)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn remove_all_only_affects_requested_modifier() {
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
        additive(5.0)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 5.0,
    );
}

#[test]
fn remove_all_from_nonexistent_modifier_is_noop() {
    let (mut domain, mut combatant) = setup();

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn remove_partial_from_single_stat() {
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
        ModifierScope::AllStats,
        RemovalAmount::Count(2)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + (10.0 * 3.0),
    );
}

#[test]
fn remove_partial_from_multiple_stats() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(10.0, 5)
    );

    add!(
        domain,
        &mut combatant,
        MOD_A,
        DEFENSE,
        additive_stacks(5.0, 4)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::Count(2)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + (10.0 * 3.0),
        DEFENSE => BASE_DEF + (5.0 * 2.0),
    );
}

#[test]
fn remove_partial_to_zero_from_every_stat() {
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
        MOD_A,
        DEFENSE,
        additive_stacks(5.0, 2)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::Count(2)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn remove_all_after_partial_remove() {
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
        ModifierScope::AllStats,
        RemovalAmount::Count(2)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
    );
}

#[test]
fn remove_all_does_not_affect_other_modifier_ids() {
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
        DEFENSE,
        additive(20.0)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF + 20.0,
    );
}

#[test]
fn removing_same_modifier_twice_is_safe() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive(10.0)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
    );
}