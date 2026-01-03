use model::{
    combatant::Combatant,
    effect::{Effect, EffectId},
};

pub trait EffectApplication {
    fn add_effect(&self, combatant: &mut Combatant, effect: &Effect);
    fn remove_effect(&self, combatant: &mut Combatant, id: &EffectId);
}
