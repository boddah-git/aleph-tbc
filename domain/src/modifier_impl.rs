use interfaces::domain::modifier_domain::ModifierDomain;
use model::{
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::modifier::{Modifier, ModifierId},
};

pub struct ModifierDomainImpl;

impl ModifierDomain for ModifierDomainImpl {
    fn add_stat_modifier(
        &self,
        combatant: &mut Combatant,
        id: ModifierId,
        stat_type: StatType,
        modifier: Modifier,
    ) {
        let stat = combatant.get_stat_mut(&stat_type);
        let modifiers = stat.modifiers();

        match modifiers.get(&id) {
            Some(current) => {
                if current.is_stackable() {
                    stat.add_stacks(&id, modifier.current_stacks());
                } else {
                    stat.remove_modifier(&id); // ? I see it as a refresh
                    stat.insert_modifier(id, modifier);
                }
            }
            None => {
                stat.insert_modifier(id, modifier);
                combatant.track_modifier(id, stat_type);
            }
        }
    }

    fn remove_modifier_group(&self, combatant: &mut Combatant, id: &ModifierId) {
        if let Some(stat_types) = combatant.untrack_modifier(id) {
            for stat_type in stat_types.iter() {
                combatant.get_stat_mut(stat_type).remove_modifier(id);
            }
        }
    }

    fn remove_modifier(&self, combatant: &mut Combatant, id: &ModifierId, stat_type: &StatType) {
        combatant.get_stat_mut(&stat_type).remove_modifier(id);
        combatant.untrack_modifier_stat(id, stat_type);
    }

    fn remove_modifier_group_stacks(
        &self,
        combatant: &mut Combatant,
        id: &ModifierId,
        stacks: usize,
    ) {
        if let Some(list) = combatant.get_tracked_modifier_stats(id).cloned() {
            let empty_stats: Vec<StatType> = list
                .iter()
                .filter_map(|stat_type| {
                    let stat = combatant.get_stat_mut(stat_type);
                    if stat.remove_stacks(id, stacks)? == 0 {
                        stat.remove_modifier(id);
                        Some(*stat_type)
                    } else {
                        None
                    }
                })
                .collect();

            // Since you cannot remove while iterating...
            if empty_stats.len() == list.len() {
                combatant.untrack_modifier(id);
            } else if !empty_stats.is_empty() {
                for stat_type in empty_stats {
                    combatant.untrack_modifier_stat(id, &stat_type);
                }
            }
        }
    }

    fn remove_modifier_stacks(
        &self,
        combatant: &mut Combatant,
        id: &ModifierId,
        stat_type: &StatType,
        stacks: usize,
    ) {
        let stat = combatant.get_stat_mut(stat_type);

        if let Some(remaining) = stat.remove_stacks(id, stacks)
            && remaining == 0
        {
            stat.remove_modifier(id);
            combatant.untrack_modifier_stat(id, stat_type);

            // If empty
            if combatant
                .get_tracked_modifier_stats(id)
                .map_or(true, |stats| stats.is_empty())
            {
                combatant.untrack_modifier(id);
            }
        };
    }
}
