mod shared;
use effect::{interface::effect::EffectDomain, model::EffectIdentity};

use crate::shared::{
    assertions::{
        assert_combatant_not_found, assert_effect_not_found, assert_exists, assert_missing,
        assert_stacks,
    },
    fixtures::*,
};

#[test]
fn add_stacks_increases_stack_count() {
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();
    domain.add_stacks(target(), None, EFFECT_A, 3).unwrap();

    assert_stacks(&domain, target(), EFFECT_A, None, 4);
}

#[test]
fn add_stacks_is_capped_at_max_stacks() {
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, Some(3));
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();
    domain.add_stacks(target(), None, EFFECT_A, 10).unwrap();

    assert_stacks(&domain, target(), EFFECT_A, None, 3);
}

#[test]
fn add_stacks_by_zero_is_a_noop() {
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();
    domain.add_stacks(target(), None, EFFECT_A, 0).unwrap();

    assert_stacks(&domain, target(), EFFECT_A, None, 1);
}

#[test]
fn add_stacks_on_missing_effect_errors() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();

    let result = domain.add_stacks(target(), None, EFFECT_B, 1);

    assert_effect_not_found(result, EFFECT_B);
}

#[test]
fn add_stacks_on_untracked_combatant_errors() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    let result = domain.add_stacks(target(), None, EFFECT_A, 1);

    assert_combatant_not_found(result, target());
}

#[test]
fn partial_remove_stacks_reduces_stacks_but_keeps_the_effect_alive() {
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();
    domain.add_stacks(target(), None, EFFECT_A, 4).unwrap(); // 5 stacks total

    let remaining = domain.remove_stacks(target(), None, EFFECT_A, 2).unwrap();

    assert_eq!(remaining, 3);
    assert_exists(&domain, target(), EFFECT_A, None);
    assert_stacks(&domain, target(), EFFECT_A, None, 3);
}

#[test]
fn remove_stacks_return_value_reflects_remaining_stacks_not_the_input() {
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();
    domain.add_stacks(target(), None, EFFECT_A, 9).unwrap(); // 10 stacks total

    let remaining = domain.remove_stacks(target(), None, EFFECT_A, 4).unwrap();

    assert_eq!(remaining, 6);
    assert_stacks(&domain, target(), EFFECT_A, None, 6);
}

#[test]
fn removing_the_last_stack_removes_the_effect() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap(); // 1 stack

    let remaining = domain.remove_stacks(target(), None, EFFECT_A, 1).unwrap();

    assert_eq!(remaining, 0);
    assert_missing(&domain, target(), EFFECT_A, None);
}

#[test]
fn removing_more_stacks_than_present_saturates_to_zero_and_removes_the_effect() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap(); // 1 stack

    let remaining = domain.remove_stacks(target(), None, EFFECT_A, 100).unwrap();

    assert_eq!(remaining, 0);
    assert_missing(&domain, target(), EFFECT_A, None);
}

#[test]
fn removing_zero_stacks_is_a_true_noop() {
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();
    domain.add_stacks(target(), None, EFFECT_A, 4).unwrap(); // 5 stacks

    let remaining = domain.remove_stacks(target(), None, EFFECT_A, 0).unwrap();

    assert_eq!(remaining, 5);
    assert_exists(&domain, target(), EFFECT_A, None);
    assert_stacks(&domain, target(), EFFECT_A, None, 5);
}

#[test]
fn remove_stacks_on_missing_effect_errors() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();

    let result = domain.remove_stacks(target(), None, EFFECT_B, 1);

    assert_effect_not_found(result, EFFECT_B);
}

#[test]
fn remove_stacks_on_untracked_combatant_errors() {
    let registry = registry([]);
    let mut domain = domain(&registry);

    let result = domain.remove_stacks(target(), None, EFFECT_A, 1);

    assert_combatant_not_found(result, target());
}
