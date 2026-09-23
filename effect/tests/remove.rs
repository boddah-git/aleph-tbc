mod shared;
use effect::interface::effect::EffectDomain;
use effect::model::EffectIdentity;
use event::model::EventType;

use crate::shared::assertions::*;
use crate::shared::fixtures::*;

#[test]
fn removing_an_existing_effect_makes_it_unreachable() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();

    let result = domain.remove_effect(target(), EFFECT_A, None);

    assert!(result.is_ok());
    assert_missing(&domain, target(), EFFECT_A, None);
}

#[test]
fn removing_nonexistent_effect_on_a_known_target_errors() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();

    let result = domain.remove_effect(target(), EFFECT_B, None);

    assert_effect_not_found(result, EFFECT_B);
}

#[test]
fn removing_from_a_target_that_never_had_effects_errors() {
    let registry = registry([]);
    let mut domain = domain(&registry);

    let result = domain.remove_effect(target(), EFFECT_A, None);

    assert!(result.is_err());
}

#[test]
fn removing_one_caster_instance_leaves_the_sibling_caster_instance_intact() {
    let effect = per_caster_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain
        .add_effect(target(), Some(caster_1()), EFFECT_A)
        .unwrap();
    domain
        .add_effect(target(), Some(caster_2()), EFFECT_A)
        .unwrap();

    domain
        .remove_effect(target(), EFFECT_A, Some(caster_1()))
        .unwrap();

    assert_missing(&domain, target(), EFFECT_A, Some(caster_1()));
    assert_exists(&domain, target(), EFFECT_A, Some(caster_2()));
}

#[test]
fn removing_last_instance_of_an_effect_frees_the_target_entirely() {
    // After the only effect on a target is removed, the target should behave
    // exactly as if it had never received any effect (e.g. ticking it errors
    // out with CombatantNotFound instead of silently doing nothing).
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();
    domain.remove_effect(target(), EFFECT_A, None).unwrap();

    let result = domain.tick(Some(target()));

    assert_combatant_not_found(result, target());
}

#[test]
fn removed_effect_no_longer_appears_in_listeners() {
    let effect = effect_with_events(
        EFFECT_A,
        EffectIdentity::Global,
        vec![EventType::OnTurnStart],
    );
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();
    domain.remove_effect(target(), EFFECT_A, None).unwrap();

    assert_eq!(domain.listeners(EventType::OnTurnStart).count(), 0);
}

#[test]
fn removed_per_caster_effect_no_longer_appears_in_effects_from() {
    let effect = per_caster_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain
        .add_effect(target(), Some(caster_1()), EFFECT_A)
        .unwrap();

    domain
        .remove_effect(target(), EFFECT_A, Some(caster_1()))
        .unwrap();

    assert_eq!(domain.effects_from(caster_1()).count(), 0);
}

#[test]
fn removing_one_effect_does_not_evict_a_sibling_effect_from_by_effect_index() {
    // Regression guard for the by_effect/by_target bookkeeping in remove_indexes:
    // removing EFFECT_A from target() shouldn't affect EFFECT_A on OTHER_target().
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();
    domain.add_effect(other_target(), None, EFFECT_A).unwrap();

    domain.remove_effect(target(), EFFECT_A, None).unwrap();

    assert_missing(&domain, target(), EFFECT_A, None);
    assert_exists(&domain, other_target(), EFFECT_A, None);
}

#[test]
fn global_effect_can_be_removed_with_the_caster_it_was_added_with() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain
        .add_effect(target(), Some(caster_1()), EFFECT_A)
        .unwrap();

    let result = domain.remove_effect(target(), EFFECT_A, Some(caster_1()));

    assert!(result.is_ok());
    assert_missing(&domain, target(), EFFECT_A, None);
}

#[test]
fn removing_from_an_untracked_target_reports_combatant_not_found() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    let result = domain.remove_effect(target(), EFFECT_A, None);

    assert_combatant_not_found(result, target());
}
