use std::{cell::RefCell, num::NonZeroUsize, rc::Rc};

use aleph_core::ids::{CombatantId, StatId, VitalId};
use effect::{
    domain::{effect::turn::TurnEffectDomain, registry::InMemoryEffectRegistry},
    interface::registry::EffectRegistry,
    model::Effect,
};
use event::domain::{DEFAULT_HISTORY_CAPACITY, EventDomain};
use rustc_hash::{FxHashMap, FxHashSet};
use slotmap::SlotMap;
use stat::interface::StatDomain;
use turn::domain::sorted::{SortOrder, SortedTurnDomain};
use vital::interface::VitalDomain;

use crate::{
    error::{ArenaError, ArenaResult},
    model::{Arena, SharedStat},
};

/// How many effects one chain of events can trigger in total.
pub const DEFAULT_MAX_TRIGGERS: u32 = 256;

/// Creates combatants first, then the domains that hold their data.
pub struct ArenaBuilder {
    combatants: SlotMap<CombatantId, ()>,
    vitals: Vec<Box<dyn VitalDomain>>,
    stats: Vec<SharedStat>,
    effects: Vec<Effect>,
    turn_order: Option<(StatId, SortOrder)>,
    history_capacity: NonZeroUsize,
    max_triggers: u32,
}

impl Default for ArenaBuilder {
    fn default() -> Self {
        Self {
            combatants: SlotMap::with_key(),
            vitals: Vec::new(),
            stats: Vec::new(),
            effects: Vec::new(),
            turn_order: None,
            history_capacity: DEFAULT_HISTORY_CAPACITY,
            max_triggers: DEFAULT_MAX_TRIGGERS,
        }
    }
}

impl ArenaBuilder {
    pub fn combatant(&mut self) -> CombatantId {
        self.combatants.insert(())
    }

    /// # Panics
    ///
    /// If more vitals are registered than a `VitalId` can number.
    pub fn vital(&mut self, domain: impl VitalDomain + 'static) -> VitalId {
        let id = VitalId::try_from(self.vitals.len()).expect("too many vitals");
        self.vitals.push(Box::new(domain));
        id
    }

    /// # Panics
    ///
    /// If more stats are registered than a `StatId` can number.
    pub fn stat(&mut self, domain: impl StatDomain + 'static) -> StatId {
        let id = StatId::try_from(self.stats.len()).expect("too many stats");
        self.stats.push(Rc::new(RefCell::new(domain)));
        id
    }

    pub fn effect(&mut self, effect: Effect) -> &mut Self {
        self.effects.push(effect);
        self
    }

    /// Orders turns by a stat. Combatants without that stat take no turns.
    pub fn turn_order(&mut self, stat: StatId, order: SortOrder) -> &mut Self {
        self.turn_order = Some((stat, order));
        self
    }

    pub fn history_capacity(&mut self, capacity: NonZeroUsize) -> &mut Self {
        self.history_capacity = capacity;
        self
    }

    /// Limits how many effects a root event and its consequences can trigger.
    pub fn max_triggers(&mut self, max: u32) -> &mut Self {
        self.max_triggers = max;
        self
    }

    pub fn build(self) -> ArenaResult<Arena> {
        let mut registry = InMemoryEffectRegistry::default();
        for effect in self.effects {
            registry.register(effect)?;
        }

        let turns = match self.turn_order {
            Some((id, order)) => {
                let stat = self
                    .stats
                    .get(usize::from(id))
                    .ok_or(ArenaError::UnknownStat(id))?;
                let actors: Vec<_> = self
                    .combatants
                    .keys()
                    .filter(|&combatant| stat.borrow().get(combatant).is_ok())
                    .collect();
                let key = Rc::clone(stat);
                let domain = SortedTurnDomain::new(actors, order, move |combatant| {
                    key.borrow().get(combatant).ok()
                })?;
                Some((id, domain))
            }
            None => None,
        };

        Ok(Arena {
            combatants: self.combatants,
            vitals: self.vitals,
            stats: self.stats,
            effects: TurnEffectDomain::new(registry),
            turns,
            events: EventDomain::with_history_capacity(self.history_capacity),
            open_actions: Vec::new(),
            used_triggers: FxHashSet::default(),
            triggered: FxHashMap::default(),
            max_triggers: self.max_triggers,
        })
    }
}
