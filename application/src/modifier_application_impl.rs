use interfaces::application::modifier_application::ModifierApplication;

pub struct ModifierApplicationImpl;

impl ModifierApplication for ModifierApplicationImpl {
    fn add_stat_modifier(
        combatant: &mut model::combatant::Combatant,
        modifier: &model::stat_modifier::StatModifier,
    ) {
        todo!()
    }
}
