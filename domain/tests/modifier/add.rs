use crate::modifier::fixtures::*;
use interfaces::domain::modifier::ModifierDomain;

#[test]
fn adds_single_additive_modifier() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive(10.0)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 10.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn adds_multiple_modifier_ids_to_same_stat() {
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

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 10.0 + 5.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn adds_same_modifier_id_to_multiple_stats() {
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
        additive(5.0)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 10.0,
        DEFENSE => BASE_DEF + 5.0,
    );
}

#[test]
fn modifiers_on_one_stat_do_not_affect_other_stats() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive(25.0)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 25.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn additive_modifier_with_multiple_stacks_is_applied() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(10.0, 3)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + (10.0 * 3.0),
    );
}

#[test]
fn multiplicative_modifier_is_applied() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        multiplicative(2.0)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK * 2.0,
    );
}

#[test]
fn multiplicative_modifier_with_multiple_stacks_is_applied() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        multiplicative_stacks(2.0, 3)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK * 2.0 * 2.0 * 2.0,
    );
}

#[test]
fn additive_and_multiplicative_modifiers_stack() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive(25.0)
    );

    add!(
        domain,
        &mut combatant,
        MOD_B,
        ATTACK,
        multiplicative(2.0)
    );

    assert_stats!(
        &combatant,
        ATTACK => (BASE_ATK + 25.0) * 2.0,
    );
}

#[test]
fn multiple_stats_accept_multiple_modifier_ids_independently() {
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

    add!(
        domain,
        &mut combatant,
        MOD_C,
        ATTACK,
        additive(5.0)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 10.0 + 5.0,
        DEFENSE => BASE_DEF + 20.0,
    );
}

#[test]
fn replacing_existing_modifier_replaces_previous_value() {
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
        ATTACK,
        additive(30.0)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 30.0,
    );
}