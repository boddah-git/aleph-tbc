use aleph_core::ids::CombatantId;

#[derive(Debug, Clone, Copy)]
pub struct TurnAdvanced {
    pub combatant_id: CombatantId,
}
