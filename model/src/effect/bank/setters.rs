use std::collections::{HashMap, HashSet};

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
    pub fn get_instances_mut(&mut self) -> &mut HashMap<EffectInstanceId, EffectInstance> {
        &mut self.instances
    }

    pub fn get_events_mut(&mut self) -> &mut HashMap<EventType, HashSet<EffectInstanceId>> {
        &mut self.events
    }

    pub fn get_events_by_effect(&mut self) -> &mut HashMap<EffectId, HashSet<EffectInstanceId>> {
        &mut self.by_effect
    }

    pub fn get_events_by_source(&mut self) -> &mut HashMap<CombatantId, HashSet<EffectInstanceId>> {
        &mut self.by_source
    }

    pub fn get_next_instance_id(&mut self) -> EffectInstanceId {
        let out = self.next_instance_id;
        self.next_instance_id += 1;
        out
    }
}
