use aleph_core::ids::{Caster, CombatantId, EffectId, Target};

pub struct EffectAdded {
    pub effect_id: EffectId,
    pub source_id: Option<Caster>,
    pub target_id: Target,
}

pub struct EffectRemoved {
    pub effect_id: EffectId,
    pub source_id: Option<Caster>,
    pub target_id: CombatantId,
}

pub struct EffectActivated {
    pub effect_id: EffectId,
}
