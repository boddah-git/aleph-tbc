use interfaces::{domain::effect::EffectDomain, error::effect_error::EffectError};
use model::effect::EffectIdentity;

use crate::effect::assertions::*;
use crate::effect::fixtures::*;

#[test]
fn adding_effect_creates_a_retrievable_instance() {
    // Arrange
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    // Act
    let result = domain.add_effect(TARGET, None, EFFECT_A);

    // Assert
    assert!(result.is_ok());
    assert_exists(&domain, TARGET, EFFECT_A, None);
}

#[test]
fn new_instance_starts_with_one_stack_and_zero_duration() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(TARGET, None, EFFECT_A).unwrap();

    assert_stacks(&domain, TARGET, EFFECT_A, None, 1);
    assert_duration(&domain, TARGET, EFFECT_A, None, 0);
}

#[test]
fn per_caster_effect_without_caster_is_rejected() {
    let effect = per_caster_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    let result = domain.add_effect(TARGET, None, EFFECT_A);

    assert!(matches!(result, Err(EffectError::IncorrectAddition())));
    assert_missing(&domain, TARGET, EFFECT_A, None);
}

#[test]
fn per_caster_effect_with_caster_is_accepted() {
    let effect = per_caster_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    let result = domain.add_effect(TARGET, Some(CASTER_1), EFFECT_A);

    assert!(result.is_ok());
    assert_exists(&domain, TARGET, EFFECT_A, Some(CASTER_1));
}

#[test]
fn per_caster_effect_from_different_casters_are_independent_instances() {
    let effect = stacking_effect(EFFECT_A, EffectIdentity::PerCaster, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(TARGET, Some(CASTER_1), EFFECT_A).unwrap();
    domain.add_effect(TARGET, Some(CASTER_2), EFFECT_A).unwrap();
    // Recast caster 1's copy only.
    domain.add_effect(TARGET, Some(CASTER_1), EFFECT_A).unwrap();

    assert_stacks(&domain, TARGET, EFFECT_A, Some(CASTER_1), 2);
    assert_stacks(&domain, TARGET, EFFECT_A, Some(CASTER_2), 1);
}

#[test]
fn global_effect_added_twice_with_no_caster_recasts_the_same_instance() {
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(TARGET, None, EFFECT_A).unwrap();
    domain.add_effect(TARGET, None, EFFECT_A).unwrap();

    assert_stacks(&domain, TARGET, EFFECT_A, None, 2);
}

#[test]
fn recast_policy_refresh_duration_resets_duration_to_zero() {
    let effect = refresh_duration_effect(EFFECT_A, EffectIdentity::Global);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(TARGET, None, EFFECT_A).unwrap();
    domain.tick(Some(TARGET)).unwrap();
    domain.tick(Some(TARGET)).unwrap();
    assert_duration(&domain, TARGET, EFFECT_A, None, 2);

    domain.add_effect(TARGET, None, EFFECT_A).unwrap();

    assert_duration(&domain, TARGET, EFFECT_A, None, 0);
}

#[test]
fn recast_policy_add_stack_increments_stacks() {
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(TARGET, None, EFFECT_A).unwrap();
    domain.add_effect(TARGET, None, EFFECT_A).unwrap();
    domain.add_effect(TARGET, None, EFFECT_A).unwrap();

    assert_stacks(&domain, TARGET, EFFECT_A, None, 3);
}

#[test]
fn recast_policy_add_stack_is_capped_at_max_stacks() {
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, Some(2));
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(TARGET, None, EFFECT_A).unwrap();
    domain.add_effect(TARGET, None, EFFECT_A).unwrap();
    domain.add_effect(TARGET, None, EFFECT_A).unwrap();

    assert_stacks(&domain, TARGET, EFFECT_A, None, 2);
}

#[test]
fn recast_policy_refresh_and_stack_resets_duration_and_adds_a_stack() {
    let effect = refresh_and_stack_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(TARGET, None, EFFECT_A).unwrap();
    domain.tick(Some(TARGET)).unwrap();
    domain.add_effect(TARGET, None, EFFECT_A).unwrap();

    assert_duration(&domain, TARGET, EFFECT_A, None, 0);
    assert_stacks(&domain, TARGET, EFFECT_A, None, 2);
}

#[test]
fn recast_policy_ignore_leaves_stacks_and_duration_untouched() {
    let effect = global_effect(EFFECT_A); // Ignore recast policy
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(TARGET, None, EFFECT_A).unwrap();
    domain.tick(Some(TARGET)).unwrap();
    domain.add_effect(TARGET, None, EFFECT_A).unwrap();

    assert_duration(&domain, TARGET, EFFECT_A, None, 1);
    assert_stacks(&domain, TARGET, EFFECT_A, None, 1);
}

#[test]
fn multiple_distinct_effects_on_the_same_target_do_not_interfere() {
    let effect_a = global_effect(EFFECT_A);
    let effect_b = global_effect(EFFECT_B);
    let registry = registry([effect_a, effect_b]);
    let mut domain = domain(&registry);

    domain.add_effect(TARGET, None, EFFECT_A).unwrap();
    domain.add_effect(TARGET, None, EFFECT_B).unwrap();

    assert_exists(&domain, TARGET, EFFECT_A, None);
    assert_exists(&domain, TARGET, EFFECT_B, None);
}

#[test]
fn same_effect_on_different_targets_are_independent() {
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(TARGET, None, EFFECT_A).unwrap();
    domain.add_effect(OTHER_TARGET, None, EFFECT_A).unwrap();
    domain.add_effect(TARGET, None, EFFECT_A).unwrap();

    assert_stacks(&domain, TARGET, EFFECT_A, None, 2);
    assert_stacks(&domain, OTHER_TARGET, EFFECT_A, None, 1);
}
