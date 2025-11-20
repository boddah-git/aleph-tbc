use interfaces::application::spell_application::SpellApplication;

pub struct SpellApplicationImpl;

impl SpellApplication for SpellApplicationImpl {
    fn cast_spell(combatant: &mut model::combatant::Combatant, spell: &model::spell::Spell) {
        todo!()
    }
}
