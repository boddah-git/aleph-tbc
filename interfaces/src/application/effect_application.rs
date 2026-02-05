use model::{
    combatant::{Combatant, CombatantId},
    effect::{effect::EffectId, instance::EffectInstanceId},
};

use crate::error::effect_error::EffectResult;

pub trait EffectApplication {
    fn add_effect(
        &self,
        target: &mut Combatant,
        caster: Option<CombatantId>,
        effect: &EffectId,
    ) -> EffectResult<EffectInstanceId>;

    fn add_effect_multi(
        &self,
        combatants: Vec<&mut Combatant>,
        effect: &EffectId,
    ) -> EffectResult<Vec<(CombatantId, EffectInstanceId)>>;

    fn remove_effect(&self, combatant: &mut Combatant, id: &EffectId) -> EffectResult<()>;

    fn remove_instance(&self, combatant: &mut Combatant, id: &EffectInstanceId)
    -> EffectResult<()>;

    fn has_effect(&self, combatant: &Combatant, id: &EffectId) -> EffectResult<bool>;

    fn get_effect_stacks(&self, combatant: &Combatant, id: &EffectId) -> EffectResult<u8>;
}
