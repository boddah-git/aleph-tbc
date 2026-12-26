use core::ids::CombatantId;

use slotmap::SlotMap;
use vital::interface::VitalDomain;

pub struct Arena {
    combatants: SlotMap<CombatantId, ()>,
    vitals: Vec<Box<dyn VitalDomain>>,
}
