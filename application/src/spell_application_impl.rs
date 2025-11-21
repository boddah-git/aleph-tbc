use interfaces::{
    application::spell_application::SpellApplication, domain::spell_domain::SpellDomain,
};
use model::{combatant::Combatant, spell::Spell};

pub struct SpellApplicationImpl<S: SpellDomain> {
    spell_domain: S,
}

impl<S: SpellDomain> SpellApplication for SpellApplicationImpl<S> {
    fn cast_spell(&self, combatant: &mut Combatant, spell: &Spell) {
        self.spell_domain.cast_spell(combatant, spell);
    }
}
