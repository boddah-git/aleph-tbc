use core::ids::{Caster, CombatantId, EffectId};
use std::{any::TypeId, hash::Hash};

use crate::error::effect::EffectError;

pub type EffectResult<T> = Result<T, EffectError>;

pub trait EffectDomain {
    type EffectInstanceType: Eq + Hash;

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
    ) -> EffectResult<&Self::EffectInstanceType>;

    fn effects_on(&self, target: CombatantId) -> impl Iterator<Item = &Self::EffectInstanceType>;
    fn effects_from(&self, caster: Caster) -> impl Iterator<Item = &Self::EffectInstanceType>;
    fn listeners(&self, event: TypeId) -> impl Iterator<Item = &Self::EffectInstanceType>;
}
