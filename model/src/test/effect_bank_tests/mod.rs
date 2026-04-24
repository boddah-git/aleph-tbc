use crate::{
    combatant::CombatantId,
    effect::{
        bank::EffectBank,
        effect::EffectId,
        instance::{EffectInstance, EffectInstanceId},
    },
    events::EventType,
};

fn make_instance(
    instance_id: EffectInstanceId,
    effect_id: EffectId,
    source_id: Option<CombatantId>,
) -> EffectInstance {
    EffectInstance::new(instance_id, effect_id, source_id)
}

fn insert(
    bank: &mut EffectBank,
    instance: EffectInstance,
    events: impl IntoIterator<Item = EventType>,
) {
    bank.insert(instance, events);
}

fn empty_bank() -> EffectBank {
    EffectBank::new()
}

mod query_by_event;
mod query_by_result;
mod query_by_source;
mod query_combined;
mod query_edge_cases;
