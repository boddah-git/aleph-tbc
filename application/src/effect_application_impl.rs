use interfaces::{
    application::effect_application::EffectApplication, domain::effect_domain::EffectDomain,
};

pub struct EffectApplicationImpl<E: EffectDomain> {
    effect_domain: E,
}

impl<E: EffectDomain> EffectApplication for EffectApplicationImpl<E> {
    fn add_effect(
        &self,
        combatant: &mut model::combatant::Combatant,
        effect: &model::effect::Effect,
    ) {
        self.effect_domain.add_effect(combatant, effect);
    }

    fn remove_effect(
        &self,
        combatant: &mut model::combatant::Combatant,
        id: &model::identifiers::EffectId,
    ) {
        self.effect_domain.remove_effect(combatant, id);
    }
}
