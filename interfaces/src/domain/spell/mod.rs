use model::{combatant::CombatantId, spell::SpellId};

pub trait SpellDomain {
    fn cast(caster: CombatantId, spell: SpellId, targets: &[CombatantId]);
    
}