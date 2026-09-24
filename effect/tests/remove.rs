mod shared;

use core::ids::{Caster, CombatantId, EffectId, Target};
use std::any::TypeId;

use effect::error::effect::EffectError;
use effect::interface::effect::EffectDomain;
use effect::model::EffectIdentity;

use crate::shared::fixtures::*;

pub struct OnEffectAdded {
    pub effect_id: EffectId,
    pub source_id: Option<Caster>,
    pub target_id: Target,
}

pub struct OnEffectRemoved {
    pub effect_id: EffectId,
    pub source_id: Option<Caster>,
    pub target_id: CombatantId,
}

#[test]
fn removing_an_existing_effect_makes_it_unreachable() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let result = domain.remove_effect(target_1, EFFECT_A, None);

    assert!(result.is_ok());
    assert!(domain.get_instance(target_1, EFFECT_A, None).is_err());
}

#[test]
fn removing_nonexistent_effect_on_a_known_target_errors() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let result = domain.remove_effect(target_1, EFFECT_B, None);

    assert!(matches!(result, Err(EffectError::EffectNotFound(EFFECT_B))));
}

#[test]
fn removing_from_a_target_that_never_had_effects_errors() {
    let (target_1, _, _, _) = setup();
    let registry = registry([]);
    let mut domain = domain(&registry);

    let result = domain.remove_effect(target_1, EFFECT_A, None);

    assert!(result.is_err());
}

#[test]
fn removing_one_caster_instance_leaves_the_sibling_caster_instance_intact() {
    let (target_1, _, caster_1, caster_2) = setup();
    let effect = per_caster_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain
        .add_effect(target_1, Some(caster_1), EFFECT_A)
        .unwrap();
    domain
        .add_effect(target_1, Some(caster_2), EFFECT_A)
        .unwrap();

    domain
        .remove_effect(target_1, EFFECT_A, Some(caster_1))
        .unwrap();

    assert!(
        domain
            .get_instance(target_1, EFFECT_A, Some(caster_1))
            .is_err()
    );
    assert!(
        domain
            .get_instance(target_1, EFFECT_A, Some(caster_2))
            .is_ok()
    );
}

#[test]
fn removing_last_instance_of_an_effect_frees_the_target_entirely() {
    // After the only effect on a target is removed, the target should behave
    // exactly as if it had never received any effect (e.g. ticking it errors
    // out with CombatantNotFound instead of silently doing nothing).
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.remove_effect(target_1, EFFECT_A, None).unwrap();

    let result = domain.tick(Some(target_1));

    assert!(matches!(
        result,
        Err(EffectError::CombatantNotFound(id)) if id == target_1
    ));
}

#[test]
fn removed_effect_no_longer_appears_in_listeners() {
    let (target_1, _, _, _) = setup();
    let effect = effect_with_events(
        EFFECT_A,
        EffectIdentity::Global,
        vec![TypeId::of::<OnEffectAdded>()],
    );
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.remove_effect(target_1, EFFECT_A, None).unwrap();

    assert_eq!(domain.listeners(TypeId::of::<OnEffectAdded>()).count(), 0);
}

#[test]
fn removed_per_caster_effect_no_longer_appears_in_effects_from() {
    let (target_1, _, caster_1, _) = setup();
    let effect = per_caster_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain
        .add_effect(target_1, Some(caster_1), EFFECT_A)
        .unwrap();

    domain
        .remove_effect(target_1, EFFECT_A, Some(caster_1))
        .unwrap();

    assert_eq!(domain.effects_from(caster_1).count(), 0);
}

#[test]
fn removing_one_effect_does_not_evict_a_sibling_effect_from_by_effect_index() {
    // Regression guard for the by_effect/by_target bookkeeping in remove_indexes:
    // removing EFFECT_A from target_1 shouldn't affect EFFECT_A on target_2.
    let (target_1, target_2, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_effect(target_2, None, EFFECT_A).unwrap();

    domain.remove_effect(target_1, EFFECT_A, None).unwrap();

    assert!(domain.get_instance(target_1, EFFECT_A, None).is_err());
    assert!(domain.get_instance(target_2, EFFECT_A, None).is_ok());
}

#[test]
fn global_effect_can_be_removed_with_the_caster_it_was_added_with() {
    let (target_1, _, caster_1, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain
        .add_effect(target_1, Some(caster_1), EFFECT_A)
        .unwrap();

    let result = domain.remove_effect(target_1, EFFECT_A, Some(caster_1));

    assert!(result.is_ok());
    assert!(domain.get_instance(target_1, EFFECT_A, None).is_err());
}

#[test]
fn removing_from_an_untracked_target_reports_combatant_not_found() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    let result = domain.remove_effect(target_1, EFFECT_A, None);

    assert!(matches!(
        result,
        Err(EffectError::CombatantNotFound(id)) if id == target_1
    ));
}
