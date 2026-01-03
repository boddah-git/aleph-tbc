use interfaces::{
    application::effect_application::EffectApplication, domain::effect_domain::EffectDomain,
};
use model::{
    combatant::Combatant,
    effect::{Effect, EffectId},
};

pub struct EffectApplicationImpl<E: EffectDomain> {
    effect_domain: E,
}

impl<E: EffectDomain> EffectApplication for EffectApplicationImpl<E> {
    fn add_effect(&self, combatant: &mut Combatant, effect: &Effect) {
        self.effect_domain.add_effect(combatant, effect);
    }

    fn remove_effect(&self, combatant: &mut Combatant, id: &EffectId) {
        self.effect_domain.remove_effect(combatant, id);
    }
}
