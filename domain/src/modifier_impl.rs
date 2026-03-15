use interfaces::domain::modifier_domain::{ModifierDomain, RemovalAmount, RemovalScope};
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
                    stat.insert_modifier(id, modifier);
                }
            }
            None => {
                stat.insert_modifier(id, modifier);
                combatant.track_modifier(id, stat_type);
            }
        }
    }

    fn remove_modifier(
        &self,
        combatant: &mut Combatant,
        id: &ModifierId,
        scope: RemovalScope,
        amount: RemovalAmount,
    ) {
        // 1. Determine which stats are being touched
        let targets = self.resolve_targets(combatant, id, scope);

        // 2. Perform the removal and collect which stats are now empty
        let emptied_stats = self.apply_removal_logic(combatant, id, targets, amount);

        // 3. Sync the combatant's tracking state
        self.finalize_tracking(combatant, id, emptied_stats);
    }
}

impl ModifierDomainImpl {
    fn resolve_targets(
        &self,
        combatant: &Combatant,
        id: &ModifierId,
        scope: RemovalScope,
    ) -> Vec<StatType> {
        match scope {
            RemovalScope::Stat(stat_type) => vec![stat_type],
            RemovalScope::All => combatant
                .get_tracked_modifier_stats(id)
                .map(|list| list.iter().cloned().collect())
                .unwrap_or_default(),
        }
    }

    fn apply_removal_logic(
        &self,
        combatant: &mut Combatant,
        id: &ModifierId,
        targets: Vec<StatType>,
        amount: RemovalAmount,
    ) -> Vec<StatType> {
        let mut emptied = Vec::new();

        for stat_type in targets {
            let stat = combatant.get_stat_mut(&stat_type);

            let is_empty = match amount {
                RemovalAmount::All => {
                    stat.remove_modifier(id);
                    true
                }
                RemovalAmount::Count(n) => stat.remove_stacks(id, n).map_or(false, |rem| rem == 0),
            };

            if is_empty {
                stat.remove_modifier(id);
                emptied.push(stat_type);
            }
        }

        emptied
    }

    fn finalize_tracking(
        &self,
        combatant: &mut Combatant,
        id: &ModifierId,
        emptied_stats: Vec<StatType>,
    ) {
        for stat_type in emptied_stats {
            combatant.untrack_modifier_stat(id, &stat_type);
        }

        let has_remaining = combatant
            .get_tracked_modifier_stats(id)
            .map_or(false, |s| !s.is_empty());

        if !has_remaining {
            combatant.untrack_modifier(id);
        }
    }
}
