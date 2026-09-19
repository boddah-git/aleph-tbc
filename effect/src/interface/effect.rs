use core::ids::{CombatantId, EffectId};
use std::hash::Hash;

use event::model::EventType;

use crate::{error::effect::EffectError, model::Caster};

pub type EffectResult<T> = Result<T, EffectError>;

pub trait EffectDomain {
    type EffectInstance: Eq + Hash;

    fn add_effect(
        &mut self,
        target: CombatantId,
        caster: Option<Caster>,
        effect: EffectId,
    ) -> EffectResult<()>;

    fn remove_effect(
        &mut self,
        target: CombatantId,
        id: EffectId,
        caster: Option<Caster>,
    ) -> EffectResult<()>;

    fn add_stacks(
        &mut self,
        target: CombatantId,
        caster: Option<Caster>,
        effect: EffectId,
        stacks: usize,
    ) -> EffectResult<usize>;
    fn remove_stacks(
        &mut self,
        target: CombatantId,
        caster: Option<Caster>,
        effect: EffectId,
        stacks: usize,
    ) -> EffectResult<usize>;

    fn tick(&mut self, target: Option<CombatantId>) -> EffectResult<()>;

    fn get_instance(
        &self,
        target: CombatantId,
        effect: EffectId,
        caster: Option<Caster>,
    ) -> EffectResult<&Self::EffectInstance>;

    fn effects_on(&self, target: CombatantId) -> impl Iterator<Item = &Self::EffectInstance>;
    fn effects_from(&self, caster: Caster) -> impl Iterator<Item = &Self::EffectInstance>;
    fn listeners(&self, event: EventType) -> impl Iterator<Item = &Self::EffectInstance>;
}
