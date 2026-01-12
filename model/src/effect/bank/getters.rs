use std::collections::HashSet;

use crate::{
    combatant::CombatantId,
    effect::{
        bank::EffectBank,
        effect::EffectId,
        instance::{EffectInstance, EffectInstanceId},
    },
    enums::event_type::EventType,
};

impl EffectBank {
    pub fn get_instance(&self, instance_id: EffectInstanceId) -> Option<&EffectInstance> {
        self.instances.get(&instance_id)
    }

    pub fn get_instances_for_event(&self, event: &EventType) -> Option<&HashSet<EffectInstanceId>> {
        self.events.get(event)
    }

    pub fn get_instances_of_effect(
        &self,
        effect_id: &EffectId,
    ) -> Option<&HashSet<EffectInstanceId>> {
        self.by_effect.get(effect_id)
    }

    pub fn get_instances_by_caster(
        &self,
        caster_id: &CombatantId,
    ) -> Option<&HashSet<EffectInstanceId>> {
        self.by_source.get(caster_id)
    }

    pub fn has_instance(&self, instance_id: EffectInstanceId) -> bool {
        self.instances.contains_key(&instance_id)
    }

    pub fn has_effect(&self, effect_id: &EffectId) -> bool {
        self.by_effect
            .get(effect_id)
            .map_or(false, |set| !set.is_empty())
    }

    pub fn instance_count(&self) -> usize {
        self.instances.len()
    }

    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (EffectInstanceId, &EffectInstance)> {
        self.instances.iter().map(|(id, instance)| (*id, instance))
    }
}
