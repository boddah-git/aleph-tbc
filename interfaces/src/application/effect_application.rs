use model::{combatant::Combatant, effect::Effect, identifiers::EffectId};

pub trait EffectApplication {
    fn add_effect(combatant: &mut Combatant, effect: &Effect);
    fn remove_effect(combatant: &mut Combatant, id: &EffectId);
}
