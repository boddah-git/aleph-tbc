use model::{combatant::Combatant, spell::Spell};

pub trait SpellService {
    fn cast_spell(combatant: &mut Combatant, spell: &Spell);
}
