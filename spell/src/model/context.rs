use aleph_core::ids::{Caster, SpellId, Target};
use getset::CopyGetters;

#[derive(Debug, Clone, Copy, CopyGetters)]
#[get_copy = "pub"]
pub struct SpellContext {
    spell_id: SpellId,
    caster: Caster,
    target: Target,
}

impl SpellContext {
    pub fn new(spell_id: SpellId, caster: Caster, target: Target) -> Self {
        Self {
            spell_id,
            caster,
            target,
        }
    }
}
