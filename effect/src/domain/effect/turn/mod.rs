use aleph_core::ids::{Caster, CombatantId, EffectId};
use std::{any::TypeId, cmp, hash::Hash};

use rustc_hash::{FxHashMap, FxHashSet};
use slotmap::SecondaryMap;

use crate::{
    domain::{effect::turn::instance::TurnEffectInstance, registry::InMemoryEffectRegistry},
    error::effect::EffectError,
    interface::{
        effect::{EffectDomain, EffectResult},
        registry::EffectRegistry,
    },
    model::{Effect, EffectIdentity, RecastPolicy},
};

pub mod instance;

/// Turn-based [`EffectDomain`]: each tick counts as one elapsed turn.
/// A real-time version would be a separate implementation of the trait.
pub struct TurnEffectDomain<R: EffectRegistry = InMemoryEffectRegistry> {
    instances: SecondaryMap<CombatantId, FxHashMap<(EffectId, Option<Caster>), TurnEffectInstance>>,

    registry: R,

    by_effect: FxHashMap<EffectId, FxHashSet<CombatantId>>,

    by_target: SecondaryMap<CombatantId, FxHashSet<(EffectId, Option<Caster>)>>,

    by_caster: FxHashMap<Caster, FxHashSet<(CombatantId, EffectId)>>,

    by_listeners: FxHashMap<TypeId, FxHashSet<(CombatantId, EffectId, Option<Caster>)>>,
}

impl<R: EffectRegistry> EffectDomain for TurnEffectDomain<R> {
    type Instance = TurnEffectInstance;
    fn add_effect(
        &mut self,
        target: CombatantId,
        caster: Option<Caster>,
        effect: EffectId,
    ) -> EffectResult<()> {
        let registered = self
            .registry
            .get_data(effect)
            .map_err(|_| EffectError::EffectNotFound(effect))?;

        if registered.identity() == EffectIdentity::PerCaster && caster.is_none() {
            return Err(EffectError::MissingCaster);
        }

        let key = self.canonical_key(effect, caster)?;
        let canonical_caster = key.1;

        // `None` means `target` is stale: its slot now belongs to a newer combatant.
        let effects = self
            .instances
            .entry(target)
            .ok_or(EffectError::CombatantNotFound(target))?
            .or_default();

        match effects.get_mut(&key) {
            Some(instance) => {
                Self::recast_instance(instance, registered);
            }
            None => {
                self.by_effect.entry(effect).or_default().insert(target);

                if let Some(entry) = self.by_target.entry(target) {
                    entry.or_default().insert(key);
                }

                if let Some(caster) = canonical_caster {
                    self.by_caster
                        .entry(caster)
                        .or_default()
                        .insert((target, effect));
                }

                for &event in registered.events() {
                    self.by_listeners.entry(event).or_default().insert((
                        target,
                        effect,
                        canonical_caster,
                    ));
                }

                effects.insert(
                    key,
                    TurnEffectInstance::new(effect, target, canonical_caster),
                );
            }
        }

        Ok(())
    }

    fn remove_effect(
        &mut self,
        target: CombatantId,
        effect: EffectId,
        caster: Option<Caster>,
    ) -> EffectResult<()> {
        let key = self.canonical_key(effect, caster)?;
        let instance = self.remove_instance(target, key)?;
        self.remove_indexes(&instance);
        Ok(())
    }

    fn tick(&mut self, target: Option<CombatantId>) -> EffectResult<()> {
        match target {
            Some(combatant) => self
                .instances
                .get_mut(combatant)
                .ok_or(EffectError::CombatantNotFound(combatant))?
                .values_mut()
                .for_each(TurnEffectInstance::tick),
            None => self
                .instances
                .values_mut()
                .flat_map(|instances| instances.values_mut())
                .for_each(TurnEffectInstance::tick),
        }

        Ok(())
    }

    fn effects_on(&self, target: CombatantId) -> impl Iterator<Item = &Self::Instance> {
        self.by_target
            .get(target)
            .into_iter()
            .flat_map(|keys| keys.iter())
            .filter_map(move |key| {
                self.instances
                    .get(target)
                    .and_then(|instances| instances.get(key))
            })
    }

    fn effects_from(&self, caster: Caster) -> impl Iterator<Item = &Self::Instance> {
        self.by_caster
            .get(&caster)
            .into_iter()
            .flat_map(|keys| keys.iter())
            .filter_map(move |(target, effect)| {
                self.instances
                    .get(*target)
                    .and_then(|instances| instances.get(&(*effect, Some(caster))))
            })
    }

    fn listeners(&self, event: TypeId) -> impl Iterator<Item = &Self::Instance> {
        self.by_listeners
            .get(&event)
            .into_iter()
            .flat_map(|keys| keys.iter())
            .filter_map(move |(target, effect, caster)| {
                self.instances
                    .get(*target)
                    .and_then(|instances| instances.get(&(*effect, *caster)))
            })
    }

    fn get_instance(
        &self,
        target: CombatantId,
        effect: EffectId,
        caster: Option<Caster>,
    ) -> EffectResult<&TurnEffectInstance> {
        let key = self.canonical_key(effect, caster)?;

        self.instances
            .get(target)
            .ok_or(EffectError::CombatantNotFound(target))?
            .get(&key)
            .ok_or(EffectError::EffectNotFound(effect))
    }

    fn add_stacks(
        &mut self,
        target: CombatantId,
        caster: Option<Caster>,
        effect: EffectId,
        stacks: usize,
    ) -> EffectResult<usize> {
        let definition = self
            .registry
            .get_data(effect)
            .map_err(|_| EffectError::EffectNotFound(effect))?;

        let key = self.canonical_key(effect, caster)?;

        let instance = self
            .instances
            .get_mut(target)
            .ok_or(EffectError::CombatantNotFound(target))?
            .get_mut(&key)
            .ok_or(EffectError::EffectNotFound(effect))?;

        let new_stacks = match definition.max_stacks() {
            Some(max) => cmp::min(instance.stacks().saturating_add(stacks), max),
            None => instance.stacks().saturating_add(stacks),
        };

        instance.set_stacks(new_stacks);

        Ok(new_stacks)
    }

    fn remove_stacks(
        &mut self,
        target: CombatantId,
        caster: Option<Caster>,
        effect: EffectId,
        stacks: usize,
    ) -> EffectResult<usize> {
        if !self.instances.contains_key(target) {
            return Err(EffectError::CombatantNotFound(target));
        }

        let key = self.canonical_key(effect, caster)?;

        let instance = self
            .instances
            .get_mut(target)
            .ok_or(EffectError::CombatantNotFound(target))?
            .get_mut(&key)
            .ok_or(EffectError::EffectNotFound(effect))?;

        let remaining_stacks = instance.remove_stacks(stacks);

        if remaining_stacks == 0 {
            self.remove_effect(target, effect, caster)?;
        }

        Ok(remaining_stacks)
    }
}

impl<R: EffectRegistry> TurnEffectDomain<R> {
    pub fn new(registry: R) -> Self {
        Self {
            instances: SecondaryMap::new(),
            registry,
            by_effect: FxHashMap::default(),
            by_target: SecondaryMap::new(),
            by_caster: FxHashMap::default(),
            by_listeners: FxHashMap::default(),
        }
    }

    fn remove_instance(
        &mut self,
        target: CombatantId,
        key: (EffectId, Option<Caster>),
    ) -> EffectResult<TurnEffectInstance> {
        let effects = self
            .instances
            .get_mut(target)
            .ok_or(EffectError::CombatantNotFound(target))?;

        let instance = effects
            .remove(&key)
            .ok_or(EffectError::EffectNotFound(key.0))?;

        if effects.is_empty() {
            self.instances.remove(target);
        }

        Ok(instance)
    }

    fn remove_from_index_if<K, V>(
        map: &mut FxHashMap<K, FxHashSet<V>>,
        key: &K,
        value: &V,
        should_remove: impl FnOnce() -> bool,
    ) where
        K: Eq + Hash,
        V: Eq + Hash,
    {
        if !should_remove() {
            return;
        }

        if let Some(set) = map.get_mut(key) {
            set.remove(value);

            if set.is_empty() {
                map.remove(key);
            }
        }
    }

    /// Same as `remove_from_index_if`, but for the one index (`by_target`)
    /// that's keyed directly by `CombatantId` and so lives in a
    /// `SecondaryMap` instead of an `FxHashMap`.
    fn remove_from_secondary_index_if<V>(
        map: &mut SecondaryMap<CombatantId, FxHashSet<V>>,
        key: CombatantId,
        value: &V,
        should_remove: impl FnOnce() -> bool,
    ) where
        V: Eq + Hash,
    {
        if !should_remove() {
            return;
        }

        if let Some(set) = map.get_mut(key) {
            set.remove(value);

            if set.is_empty() {
                map.remove(key);
            }
        }
    }

    fn remove_indexes(&mut self, instance: &TurnEffectInstance) {
        let target = instance.target();
        let effect = instance.effect();
        let caster = instance.caster();

        // Is there still an instance with this exact identity?
        let has_same_instance = self
            .instances
            .get(target)
            .is_some_and(|effects| effects.contains_key(&(effect, caster)));

        // Is there still any instance of this effect on the target?
        let has_same_effect = self
            .instances
            .get(target)
            .is_some_and(|effects| effects.keys().any(|(effect_id, _)| *effect_id == effect));

        // Remove from by_target only if this exact instance disappeared.
        Self::remove_from_secondary_index_if(
            &mut self.by_target,
            target,
            &(effect, caster),
            || !has_same_instance,
        );

        // Remove from by_effect only if the target no longer has the effect.
        Self::remove_from_index_if(&mut self.by_effect, &effect, &target, || !has_same_effect);

        // Remove from by_caster only if this exact caster no longer has the effect on the target.
        if let Some(caster) = caster {
            Self::remove_from_index_if(&mut self.by_caster, &caster, &(target, effect), || {
                !has_same_instance
            });
        }

        // Remove listeners only if no identical instance remains.
        if !has_same_instance && let Ok(definition) = self.registry.get_data(effect) {
            for &event in definition.events() {
                Self::remove_from_index_if(
                    &mut self.by_listeners,
                    &event,
                    &(target, effect, caster),
                    || true,
                );
            }
        }
    }

    fn canonical_key(
        &self,
        effect: EffectId,
        caster: Option<Caster>,
    ) -> EffectResult<(EffectId, Option<Caster>)> {
        let effect = self
            .registry
            .get_data(effect)
            .map_err(|_| EffectError::EffectNotFound(effect))?;

        Ok(match effect.identity() {
            EffectIdentity::Global => (effect.effect_id(), None),
            EffectIdentity::PerCaster => (effect.effect_id(), caster),
        })
    }

    fn recast_instance(instance: &mut TurnEffectInstance, effect: &Effect) {
        let policy = effect.recast_policy();

        if matches!(
            policy,
            RecastPolicy::RefreshDuration | RecastPolicy::RefreshAndStack
        ) {
            instance.reset_elapsed_turns();
        }

        if matches!(
            policy,
            RecastPolicy::AddStack | RecastPolicy::RefreshAndStack
        ) {
            let stacks = instance.stacks().saturating_add(1);
            instance.set_stacks(effect.max_stacks().map_or(stacks, |max| stacks.min(max)));
        }
    }
}
