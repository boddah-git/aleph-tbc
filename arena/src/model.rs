use aleph_core::ids::CombatantId;

use effect::domain::{effect::turn::TurnEffectDomain, registry::InMemoryEffectRegistry};
use event::domain::EventDomain;
use slotmap::SlotMap;
use stat::interface::StatDomain;
use vital::interface::VitalDomain;

/// Owns every combatant and the domains that hold their data.
pub struct Arena<Stat> {
    combatants: SlotMap<CombatantId, ()>,
    vitals: Vec<Box<dyn VitalDomain>>,
    stats: Option<Box<dyn StatDomain<StatId = Stat>>>,
    effects: TurnEffectDomain,
    events: EventDomain,
}

impl<Stat> Arena<Stat> {
    pub fn new(registry: InMemoryEffectRegistry) -> Self {
        Self {
            combatants: SlotMap::with_key(),
            vitals: Vec::new(),
            stats: None,
            effects: TurnEffectDomain::new(registry),
            events: EventDomain::new(),
        }
    }

    /// Mints a new combatant id. Only the arena should create ids.
    pub fn spawn(&mut self) -> CombatantId {
        self.combatants.insert(())
    }

    pub fn contains(&self, combatant: CombatantId) -> bool {
        self.combatants.contains_key(combatant)
    }
}
