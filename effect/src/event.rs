use aleph_core::ids::{Caster, CombatantId, EffectId};

/// Also emitted when an existing effect is recast.
#[derive(Debug, Clone, Copy)]
pub struct EffectAdded {
    pub effect_id: EffectId,
    pub source_id: Option<Caster>,
    pub target_id: CombatantId,
}

#[derive(Debug, Clone, Copy)]
pub struct EffectRemoved {
    pub effect_id: EffectId,
    pub source_id: Option<Caster>,
    pub target_id: CombatantId,
}

#[derive(Debug, Clone, Copy)]
pub struct EffectStacksChanged {
    pub effect_id: EffectId,
    pub source_id: Option<Caster>,
    pub target_id: CombatantId,
    pub stacks: usize,
}

/// `target_id` is `None` when every combatant's effects ticked.
#[derive(Debug, Clone, Copy)]
pub struct EffectsTicked {
    pub target_id: Option<CombatantId>,
}
