use model::{
    combatant::Combatant,
    effect::{effect::EffectId, instance::EffectInstance},
};

pub trait EffectApplication {
    fn add_effect(&self, combatant: &mut Combatant, effect: &EffectInstance);
    fn remove_effect(&self, combatant: &mut Combatant, id: &EffectId);
}
