use model::{combatant::Combatant, spell::Spell};

pub trait SpellDomain {
    fn cast_spell(combatant: &mut Combatant, spell: &Spell);
}
