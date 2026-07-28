use std::hash::Hash;

use getset::{CopyGetters, Getters, MutGetters};
use model::{
    combatant::CombatantId,
    effect::{Caster, EffectId},
};

#[derive(Getters, CopyGetters, MutGetters, PartialEq, Eq)]
pub struct DefaultEffectInstance {
    #[get_copy = "pub"]
    effect: EffectId,
    #[get_copy = "pub"]
    target: CombatantId,
    #[get_copy = "pub"]
    caster: Option<Caster>,

    #[get_copy = "pub"]
    stacks: usize,

    #[get_copy = "pub"]
    duration: usize,
}

impl DefaultEffectInstance {
    pub fn new(effect: EffectId, target: CombatantId, caster: Option<Caster>) -> Self {
        Self {
            effect,
            target,
            caster,
            stacks: 1,
            duration: 0,
        }
    }

    pub(crate) fn tick(&mut self) {
        self.duration += 1;
    }

    pub(crate) fn set_duration(&mut self, duration: usize) {
        self.duration = duration;
    }

    pub(crate) fn set_stacks(&mut self, stacks: usize) {
        self.stacks = stacks;
    }

    pub(crate) fn remove_stacks(&mut self, stacks: usize) -> usize {
        self.stacks = self.stacks.saturating_sub(stacks);
        self.stacks
    }
}

impl Hash for DefaultEffectInstance {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.effect.hash(state);
        self.target.hash(state);
        self.caster.hash(state);
    }
}
