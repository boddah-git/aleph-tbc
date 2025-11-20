use std::collections::HashSet;

use interfaces::domain::effect_domain::EffectDomain;
use model::{combatant::Combatant, effect::Effect, identifiers::EffectId};

pub struct EffectDomainImpl;

impl EffectDomain for EffectDomainImpl {
    fn add_effect(&self, combatant: &mut Combatant, effect: &Effect) {
        combatant
            .active_effects
            .insert(effect.id.clone(), effect.clone());

        for event_type in &effect.triggers {
            if let Some(set) = combatant.effect_triggers.get_mut(&event_type) {
                set.insert(effect.id.clone());
            } else {
                combatant
                    .effect_triggers
                    .insert(event_type.clone(), HashSet::from([effect.id.clone()]));
            };
        }
    }

    fn remove_effect(&self, combatant: &mut Combatant, id: &EffectId) {
        if let Some(effect) = combatant.active_effects.get(id) {
            for event_type in &effect.triggers {
                if let Some(set) = combatant.effect_triggers.get_mut(event_type) {
                    set.remove(id);
                };
            }

            combatant.active_effects.remove(id);
        }
    }
}
