use model::{combatant::Combatant, spell::Spell};

pub trait SpellDomain {
    fn cast_spell(&self, combatant: &mut Combatant, spell: &Spell);
}
