use core::ids::CombatantId;

use effect::domain::effect::default::DefaultEffectDomain;
use event::domain::EventDomain;
use slotmap::SlotMap;
use stat::interface::StatDomain;
use vital::interface::VitalDomain;

pub struct TBCArena<'a, Stat> {
    combatants: SlotMap<CombatantId, ()>,
    vitals: Vec<Box<dyn VitalDomain>>,
    stats: Option<Box<dyn StatDomain<StatId = Stat>>>,
    effects: DefaultEffectDomain<'a>,
    events: EventDomain,
}
