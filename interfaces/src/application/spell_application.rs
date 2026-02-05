use model::{combatant::Combatant, spell::Spell};

pub trait SpellApplication {
    fn cast_spell(&self, caster: &mut Combatant, target: &mut Combatant, spell: &Spell);
}
