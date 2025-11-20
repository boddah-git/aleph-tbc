use model::{combatant::Combatant, spell::Spell};

pub trait SpellApplication {
    fn cast_spell(&self, combatant: &mut Combatant, spell: &Spell);
}
