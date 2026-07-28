use domain::{effect::default::DefaultEffectDomain, effect_registry::DefaultEffectRegistry};
// ADJUST ME: wherever your crate re-exports these from.
use model::{
    combatant::CombatantId,
    effect::{Caster, Effect, EffectId, EffectIdentity, RecastPolicy},
    events::EventType,
};

// --- Identifiers -------------------------------------------------------

pub const EFFECT_A: EffectId = 1;
pub const EFFECT_B: EffectId = 2;
pub const EFFECT_C: EffectId = 3;

pub const TARGET: CombatantId = 100;
pub const OTHER_TARGET: CombatantId = 200;

pub const CASTER_1: Caster = Caster::Combatant(1);
pub const CASTER_2: Caster = Caster::Combatant(2);

// --- Domain --------------------------------------------------------------
pub fn registry<I>(effects: I) -> DefaultEffectRegistry
where
    I: IntoIterator<Item = Effect>,
{
    DefaultEffectRegistry::new(effects)
}

pub fn domain(registry: &DefaultEffectRegistry) -> DefaultEffectDomain<'_, DefaultEffectRegistry> {
    DefaultEffectDomain::new(registry)
}

// --- Effect builders -------------------------------------------------------
//
// Each builder produces the smallest valid `Effect` for the behavior under
// test. Prefer these over calling `Effect::new` directly in test bodies so
// that intent ("this is the stacking one", "this is the one with events")
// is visible at the call site.

/// Global identity, `Ignore` recast (no-op on recast), unlimited stacks, no events.
pub fn global_effect(id: EffectId) -> Effect {
    Effect::new(
        id,
        Vec::<EventType>::new(),
        RecastPolicy::Ignore,
        EffectIdentity::Global,
        None,
    )
}

/// `PerCaster` identity, `Ignore` recast, unlimited stacks, no events.
pub fn per_caster_effect(id: EffectId) -> Effect {
    Effect::new(
        id,
        Vec::<EventType>::new(),
        RecastPolicy::Ignore,
        EffectIdentity::PerCaster,
        None,
    )
}

/// `RefreshDuration` recast policy, no events, unlimited stacks.
pub fn refresh_duration_effect(id: EffectId, identity: EffectIdentity) -> Effect {
    Effect::new(
        id,
        Vec::<EventType>::new(),
        RecastPolicy::RefreshDuration,
        identity,
        None,
    )
}

/// `AddStack` recast policy, no events.
pub fn stacking_effect(
    id: EffectId,
    identity: EffectIdentity,
    max_stacks: Option<usize>,
) -> Effect {
    Effect::new(
        id,
        Vec::<EventType>::new(),
        RecastPolicy::AddStack,
        identity,
        max_stacks,
    )
}

/// `RefreshAndStack` recast policy, no events.
pub fn refresh_and_stack_effect(
    id: EffectId,
    identity: EffectIdentity,
    max_stacks: Option<usize>,
) -> Effect {
    Effect::new(
        id,
        Vec::<EventType>::new(),
        RecastPolicy::RefreshAndStack,
        identity,
        max_stacks,
    )
}

/// `Ignore` recast policy with an explicit set of listened events.
pub fn effect_with_events(
    id: EffectId,
    identity: EffectIdentity,
    events: Vec<EventType>,
) -> Effect {
    Effect::new(id, events, RecastPolicy::Ignore, identity, None)
}
