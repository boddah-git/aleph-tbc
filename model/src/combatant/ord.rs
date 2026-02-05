use crate::{combatant::Combatant, enums::stat_type::StatType};

impl PartialOrd for Combatant {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Combatant {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.stats
            .get_stat_value(StatType::Initiative)
            .total_cmp(&other.stats.get_stat_value(StatType::Initiative))
    }
}
