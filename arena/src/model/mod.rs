mod action;
mod effect;
mod publish;
mod stat;
mod turn;
mod vital;

pub use action::Action;

use std::{cell::RefCell, rc::Rc};

use ::effect::domain::effect::turn::TurnEffectDomain;
use ::stat::interface::StatDomain;
use ::turn::domain::sorted::SortedTurnDomain;
use ::vital::interface::VitalDomain;
use aleph_core::ids::{CombatantId, StatId};
use event::{
    domain::{EventDomain, HistoryCursor},
    filter::{EventFilter, FilteredReader},
    model::{EventId, EventRecord},
};
use rustc_hash::{FxHashMap, FxHashSet};
use slotmap::SlotMap;

use crate::{
    builder::ArenaBuilder,
    error::{ArenaError, ArenaResult},
};

pub(crate) type SharedStat = Rc<RefCell<dyn StatDomain>>;

pub(crate) struct OpenAction {
    pub(crate) record: EventRecord,
    pub(crate) countered: bool,
}

/// A single battle: an API over its features. Every change made through it is
/// published as an event.
///
/// The arena runs no game code. Spells and effects are the frontend's own
/// functions, which call these methods.
pub struct Arena {
    pub(crate) combatants: SlotMap<CombatantId, ()>,
    pub(crate) vitals: Vec<Box<dyn VitalDomain>>,
    pub(crate) stats: Vec<SharedStat>,
    pub(crate) effects: TurnEffectDomain,
    pub(crate) turns: Option<(StatId, SortedTurnDomain)>,
    pub(crate) events: EventDomain,
    /// Announced actions that haven't ended, innermost last.
    pub(crate) open_actions: Vec<OpenAction>,
    pub(crate) used_triggers: FxHashSet<EventId>,
    /// Effects triggered so far by each root event.
    pub(crate) triggered: FxHashMap<EventId, u32>,
    pub(crate) max_triggers: u32,
}

impl Arena {
    pub fn builder() -> ArenaBuilder {
        ArenaBuilder::default()
    }

    pub fn contains(&self, combatant: CombatantId) -> bool {
        self.combatants.contains_key(combatant)
    }

    /// A reader for the events accepted by `filter`, starting with the next
    /// one. It doesn't borrow the arena and can be moved to another thread.
    pub fn listen(&self, filter: EventFilter) -> FilteredReader<HistoryCursor> {
        FilteredReader::new(self.events.reader_at_end(), filter)
    }

    pub(crate) fn ensure_contains(&self, combatant: CombatantId) -> ArenaResult<()> {
        if self.contains(combatant) {
            Ok(())
        } else {
            Err(ArenaError::UnknownCombatant(combatant))
        }
    }
}
