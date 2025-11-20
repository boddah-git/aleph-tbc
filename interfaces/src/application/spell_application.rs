use model::{combatant::Combatant, spell::Spell};

pub trait SpellApplication {
    fn cast_spell(combatant: &mut Combatant, spell: &Spell);
}
