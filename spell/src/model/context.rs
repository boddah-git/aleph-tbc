use core::ids::{Caster, SpellId, Target};

pub struct SpellContext {
    spell_id: SpellId,
    caster: Caster,
    target: Target,
}
