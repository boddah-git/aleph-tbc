mod shared;
use effect::{error::effect::EffectError, interface::effect::EffectDomain, model::EffectIdentity};

use crate::shared::fixtures::*;

#[test]
fn adding_effect_creates_a_retrievable_instance() {
    // Arrange
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    // Act
    let result = domain.add_effect(target_1, None, EFFECT_A);

    // Assert
    assert!(result.is_ok());
    assert!(domain.get_instance(target_1, EFFECT_A, None).is_ok());
}

#[test]
fn new_instance_starts_with_one_stack_and_zero_duration() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.stacks(), 1);
    assert_eq!(instance.elapsed_turns(), 0);
}

#[test]
fn per_caster_effect_without_caster_is_rejected() {
    let (target_1, _, _, _) = setup();
    let effect = per_caster_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    let result = domain.add_effect(target_1, None, EFFECT_A);

    assert!(matches!(result, Err(EffectError::MissingCaster)));
    assert!(domain.get_instance(target_1, EFFECT_A, None).is_err());
}

#[test]
fn per_caster_effect_with_caster_is_accepted() {
    let (target_1, _, caster_1, _) = setup();
    let effect = per_caster_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    let result = domain.add_effect(target_1, Some(caster_1), EFFECT_A);

    assert!(result.is_ok());
    assert!(
        domain
            .get_instance(target_1, EFFECT_A, Some(caster_1))
            .is_ok()
    );
}

#[test]
fn per_caster_effect_from_different_casters_are_independent_instances() {
    let (target_1, _, caster_1, caster_2) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::PerCaster, None);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain
        .add_effect(target_1, Some(caster_1), EFFECT_A)
        .unwrap();
    domain
        .add_effect(target_1, Some(caster_2), EFFECT_A)
        .unwrap();
    // Recast caster 1's copy only.
    domain
        .add_effect(target_1, Some(caster_1), EFFECT_A)
        .unwrap();

    let inst1 = domain
        .get_instance(target_1, EFFECT_A, Some(caster_1))
        .unwrap();
    let inst2 = domain
        .get_instance(target_1, EFFECT_A, Some(caster_2))
        .unwrap();

    assert_eq!(inst1.stacks(), 2);
    assert_eq!(inst2.stacks(), 1);
}

#[test]
fn global_effect_added_twice_with_no_caster_recasts_the_same_instance() {
    let (target_1, _, _, _) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.stacks(), 2);
}

#[test]
fn recast_policy_refresh_duration_resets_duration_to_zero() {
    let (target_1, _, _, _) = setup();
    let effect = refresh_duration_effect(EFFECT_A, EffectIdentity::Global);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.tick(Some(target_1)).unwrap();
    domain.tick(Some(target_1)).unwrap();

    let instance_before = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance_before.elapsed_turns(), 2);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let instance_after = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance_after.elapsed_turns(), 0);
}

#[test]
fn recast_policy_add_stack_increments_stacks() {
    let (target_1, _, _, _) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.stacks(), 3);
}

#[test]
fn recast_policy_add_stack_is_capped_at_max_stacks() {
    let (target_1, _, _, _) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, Some(2));
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.stacks(), 2);
}

#[test]
fn recast_policy_refresh_and_stack_resets_duration_and_adds_a_stack() {
    let (target_1, _, _, _) = setup();
    let effect = refresh_and_stack_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.tick(Some(target_1)).unwrap();
    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.elapsed_turns(), 0);
    assert_eq!(instance.stacks(), 2);
}

#[test]
fn recast_policy_ignore_leaves_stacks_and_duration_untouched() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A); // Ignore recast policy
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.tick(Some(target_1)).unwrap();
    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.elapsed_turns(), 1);
    assert_eq!(instance.stacks(), 1);
}

#[test]
fn multiple_distinct_effects_on_the_same_target_do_not_interfere() {
    let (target_1, _, _, _) = setup();
    let effect_a = global_effect(EFFECT_A);
    let effect_b = global_effect(EFFECT_B);
    let registry = registry([effect_a, effect_b]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_effect(target_1, None, EFFECT_B).unwrap();

    assert!(domain.get_instance(target_1, EFFECT_A, None).is_ok());
    assert!(domain.get_instance(target_1, EFFECT_B, None).is_ok());
}

#[test]
fn same_effect_on_different_targets_are_independent() {
    let (target_1, target_2, _, _) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_effect(target_2, None, EFFECT_A).unwrap();
    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let inst1 = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    let inst2 = domain.get_instance(target_2, EFFECT_A, None).unwrap();

    assert_eq!(inst1.stacks(), 2);
    assert_eq!(inst2.stacks(), 1);
}
