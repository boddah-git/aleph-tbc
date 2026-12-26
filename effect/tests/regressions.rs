mod shared;

use aleph_core::ids::{Caster, CombatantId};
use effect::{error::effect::EffectError, interface::effect::EffectDomain};
use shared::fixtures::*;
use slotmap::SlotMap;

#[test]
fn global_effect_stacks_can_be_removed_with_the_caster_that_added_it() {
    let (target, _, caster, _) = setup();
    let registry = registry([global_effect(EFFECT_A)]);
    let mut domain = domain(registry);
    domain.add_effect(target, Some(caster), EFFECT_A).unwrap();

    let remaining = domain.remove_stacks(target, Some(caster), EFFECT_A, 1);

    assert!(matches!(remaining, Ok(0)));
}

#[test]
fn adding_to_a_stale_id_errors_instead_of_panicking() {
    let mut combatants: SlotMap<CombatantId, ()> = SlotMap::with_key();
    let stale = combatants.insert(());
    combatants.remove(stale);
    let reused = combatants.insert(());
    let registry = registry([global_effect(EFFECT_A)]);
    let mut domain = domain(registry);
    domain.add_effect(reused, None::<Caster>, EFFECT_A).unwrap();

    let result = domain.add_effect(stale, None, EFFECT_A);

    assert!(matches!(result, Err(EffectError::CombatantNotFound(id)) if id == stale));
}
