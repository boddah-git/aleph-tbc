use aleph_core::ids::{Caster, CombatantId, EffectId};
use effect::{
    event::{EffectAdded, EffectRemoved, EffectStacksChanged, EffectsTicked},
    interface::effect::EffectDomain,
};

use crate::{error::ArenaResult, model::Arena};

impl Arena {
    /// Stacks of an effect, or 0 if it isn't there.
    pub fn effect_stacks(
        &self,
        target: CombatantId,
        effect: EffectId,
        source: Option<Caster>,
    ) -> usize {
        self.effects
            .get_instance(target, effect, source)
            .map_or(0, |instance| instance.stacks())
    }

    pub fn add_effect(
        &mut self,
        target: CombatantId,
        source: Option<Caster>,
        effect: EffectId,
    ) -> ArenaResult<()> {
        self.ensure_contains(target)?;
        self.effects.add_effect(target, source, effect)?;
        self.emit(EffectAdded {
            effect_id: effect,
            source_id: source,
            target_id: target,
        })
    }

    pub fn remove_effect(
        &mut self,
        target: CombatantId,
        source: Option<Caster>,
        effect: EffectId,
    ) -> ArenaResult<()> {
        self.effects.remove_effect(target, effect, source)?;
        self.emit(EffectRemoved {
            effect_id: effect,
            source_id: source,
            target_id: target,
        })
    }

    pub fn add_effect_stacks(
        &mut self,
        target: CombatantId,
        source: Option<Caster>,
        effect: EffectId,
        stacks: usize,
    ) -> ArenaResult<usize> {
        let total = self.effects.add_stacks(target, source, effect, stacks)?;
        self.emit(EffectStacksChanged {
            effect_id: effect,
            source_id: source,
            target_id: target,
            stacks: total,
        })?;
        Ok(total)
    }

    pub fn remove_effect_stacks(
        &mut self,
        target: CombatantId,
        source: Option<Caster>,
        effect: EffectId,
        stacks: usize,
    ) -> ArenaResult<usize> {
        let total = self.effects.remove_stacks(target, source, effect, stacks)?;
        if total == 0 {
            self.emit(EffectRemoved {
                effect_id: effect,
                source_id: source,
                target_id: target,
            })?;
        } else {
            self.emit(EffectStacksChanged {
                effect_id: effect,
                source_id: source,
                target_id: target,
                stacks: total,
            })?;
        }
        Ok(total)
    }

    pub fn tick_effects(&mut self, target: Option<CombatantId>) -> ArenaResult<()> {
        self.effects.tick(target)?;
        self.emit(EffectsTicked { target_id: target })
    }
}
