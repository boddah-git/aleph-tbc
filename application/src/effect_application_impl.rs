use interfaces::application::effect_application::EffectApplication;

pub struct EffectApplicationImpl;

impl EffectApplication for EffectApplicationImpl {
    fn add_effect(combatant: &mut model::combatant::Combatant, effect: &model::effect::Effect) {
        todo!()
    }

    fn remove_effect(
        combatant: &mut model::combatant::Combatant,
        id: &model::identifiers::EffectId,
    ) {
        todo!()
    }
}
