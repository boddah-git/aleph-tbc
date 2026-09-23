use core::ids::{Caster, CombatantId, EffectId};
use std::{cmp, hash::Hash};

use event::model::EventType;
use rustc_hash::{FxHashMap, FxHashSet};
use slotmap::SecondaryMap;

use crate::{
    domain::effect::default::instance::DefaultEffectInstance,
    error::effect::EffectError,
    interface::{
        effect::{EffectDomain, EffectResult},
        registry::EffectRegistry,
    },
    model::{Effect, EffectIdentity, RecastPolicy},
};

pub mod instance;

pub struct DefaultEffectDomain<'a, R: EffectRegistry> {
    instances:
        SecondaryMap<CombatantId, FxHashMap<(EffectId, Option<Caster>), DefaultEffectInstance>>,

    registry: &'a R,

    by_effect: FxHashMap<EffectId, FxHashSet<CombatantId>>,

    by_target: SecondaryMap<CombatantId, FxHashSet<(EffectId, Option<Caster>)>>,

    by_caster: FxHashMap<Caster, FxHashSet<(CombatantId, EffectId)>>,

    by_listeners: FxHashMap<EventType, FxHashSet<(CombatantId, EffectId, Option<Caster>)>>,
}

impl<'a, R: EffectRegistry> EffectDomain for DefaultEffectDomain<'a, R> {
    type EffectInstance = DefaultEffectInstance;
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
            return Err(EffectError::IncorrectAddition());
        }

        let key = self.canonical_key(effect, caster)?;
        let canonical_caster = key.1;

        let effects = Self::secondary_entry(&mut self.instances, target);

        match effects.get_mut(&key) {
            Some(instance) => {
                Self::recast_instance(instance, registered)?;
            }
            None => {
                self.by_effect.entry(effect).or_default().insert(target);

                Self::secondary_entry(&mut self.by_target, target).insert(key);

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
                    DefaultEffectInstance::new(effect, target, canonical_caster),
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
            Some(combatant) => self.tick_combatant(combatant),
            None => self
                .instances
                .keys()
                .collect::<Vec<_>>()
                .into_iter()
                .try_for_each(|combatant| self.tick_combatant(combatant)),
        }
    }

    fn effects_on(&self, target: CombatantId) -> impl Iterator<Item = &Self::EffectInstance> {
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

    fn effects_from(&self, caster: Caster) -> impl Iterator<Item = &Self::EffectInstance> {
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

    fn listeners(&self, event: EventType) -> impl Iterator<Item = &Self::EffectInstance> {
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
    ) -> EffectResult<&DefaultEffectInstance> {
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
        let map = self
            .instances
            .get_mut(target)
            .ok_or(EffectError::CombatantNotFound(target))?;

        let instance = map
            .get_mut(&(effect, caster))
            .ok_or(EffectError::EffectNotFound(effect))?;

        let remaining_stacks = instance.remove_stacks(stacks);

        if remaining_stacks == 0 {
            self.remove_effect(target, effect, caster)?;
        }

        Ok(remaining_stacks)
    }
}

impl<'a, R: EffectRegistry> DefaultEffectDomain<'a, R> {
    pub fn new(effects: &'a R) -> Self {
        Self {
            instances: SecondaryMap::new(),
            registry: effects,
            by_effect: FxHashMap::default(),
            by_target: SecondaryMap::new(),
            by_caster: FxHashMap::default(),
            by_listeners: FxHashMap::default(),
        }
    }

    /// Gets the entry for `key`, inserting `V::default()` if absent — the
    /// `SecondaryMap` equivalent of `HashMap::entry(..).or_default()`.
    /// Takes an explicit `&mut SecondaryMap<..>` (rather than `&mut self`)
    /// so callers can still borrow other fields of `self` afterwards.
    fn secondary_entry<V: Default>(
        map: &mut SecondaryMap<CombatantId, V>,
        key: CombatantId,
    ) -> &mut V {
        if !map.contains_key(key) {
            map.insert(key, V::default());
        }
        map.get_mut(key).expect("just inserted above")
    }

    fn remove_instance(
        &mut self,
        target: CombatantId,
        key: (EffectId, Option<Caster>),
    ) -> EffectResult<DefaultEffectInstance> {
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

    fn remove_indexes(&mut self, instance: &DefaultEffectInstance) {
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

    fn tick_combatant(&mut self, combatant: CombatantId) -> EffectResult<()> {
        let instances = self
            .instances
            .get_mut(combatant)
            .ok_or(EffectError::CombatantNotFound(combatant))?;

        for instance in instances.values_mut() {
            instance.tick();
        }

        Ok(())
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

    fn recast_instance(instance: &mut DefaultEffectInstance, effect: &Effect) -> EffectResult<()> {
        match effect.recast_policy() {
            RecastPolicy::RefreshDuration => {
                instance.set_duration(0);
            }

            RecastPolicy::AddStack => {
                let stacks = match effect.max_stacks() {
                    Some(max) => cmp::min(instance.stacks() + 1, max),
                    None => instance.stacks() + 1,
                };

                instance.set_stacks(stacks);
            }

            RecastPolicy::RefreshAndStack => {
                instance.set_duration(0);

                let stacks = match effect.max_stacks() {
                    Some(max) => cmp::min(instance.stacks() + 1, max),
                    None => instance.stacks() + 1,
                };

                instance.set_stacks(stacks);
            }

            RecastPolicy::Ignore => {}
        }

        Ok(())
    }
}
