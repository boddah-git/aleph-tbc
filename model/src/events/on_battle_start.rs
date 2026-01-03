use serde::{Deserialize, Serialize};

use crate::{
    combatant::CombatantId, enums::event_type::Event, events::event_list_builder::EventListBuilder,
};

// Battle flow event data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BattleStartData {
    pub combatants: Vec<CombatantId>,
}

impl EventListBuilder {
    pub fn on_battle_start(self, combatants: Vec<CombatantId>) -> Self {
        self.add(Event::OnBattleStart(BattleStartData { combatants }))
    }
}
