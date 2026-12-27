use std::{
    cmp::Ordering,
    collections::{HashMap, VecDeque},
};

use aleph_core::ids::CombatantId;
use stat::interface::StatDomain;
use std::hash::Hash;

use crate::{
    error::TurnError,
    interface::{TurnDomain, TurnResult},
};

#[derive(Clone, Copy)]
pub enum SortOrder {
    Ascending,
    Descending,
}

pub struct StatOrderedTurnDomain<'a, StatId> {
    id: StatId,
    stat_domain: &'a dyn StatDomain<StatId = StatId>,

    queue: VecDeque<CombatantId>,
    sort_order: SortOrder,

    current_turn: usize,
}

impl<'a, StatId> TurnDomain for StatOrderedTurnDomain<'a, StatId>
where
    StatId: Copy + Eq + Hash,
{
    fn peek_current(&self) -> crate::interface::TurnResult<CombatantId> {
        self.queue.front().copied().ok_or(TurnError::NoCombatants)
    }

    fn next(&mut self) -> crate::interface::TurnResult<()> {
        self.queue.rotate_left(1);
        self.current_turn = (self.current_turn + 1) % self.queue.len();

        if self.current_turn == 0 {
            let _ = self.sort();
        }

        Ok(())
    }

    fn iter(&self) -> impl Iterator<Item = CombatantId> {
        self.queue.iter().copied()
    }

    fn add_combatant(&mut self, combatant: CombatantId) -> TurnResult<()> {
        // Capture who is currently acting before re-sorting (if the queue isn't empty)
        let current_id = self.queue.front().copied();

        // Avoid duplicates
        if !self.queue.contains(&combatant) {
            self.queue.push_back(combatant);
        }

        // Validates `combatant` in `stat_domain` and re-sorts the queue
        self.sort()?;

        // Rotate so the previous current combatant is back at the front
        if let Some(current_id) = current_id {
            if let Some(pos) = self.queue.iter().position(|&id| id == current_id) {
                self.queue.rotate_left(pos);
                self.current_turn = pos % self.queue.len();
            }
        }

        Ok(())
    }
}

impl<'a, StatId> StatOrderedTurnDomain<'a, StatId>
where
    StatId: Copy + Eq + Hash,
{
    fn sorted_deque<I>(
        combatants: I,
        stat_domain: &dyn StatDomain<StatId = StatId>,
        stat_id: StatId,
        order: SortOrder,
    ) -> TurnResult<VecDeque<CombatantId>>
    where
        I: IntoIterator<Item = CombatantId>,
    {
        let mut stats: HashMap<CombatantId, f64> = HashMap::new();

        for id in combatants {
            if let std::collections::hash_map::Entry::Vacant(entry) = stats.entry(id) {
                let val = stat_domain
                    .get_stat(id, stat_id)
                    .map_err(|_| TurnError::CombatantNotFound(id))?;
                entry.insert(val);
            }
        }

        let mut pairs: Vec<(CombatantId, f64)> = stats.into_iter().collect();
        pairs.sort_by(|(_, a), (_, b)| match order {
            SortOrder::Ascending => a.total_cmp(b),
            SortOrder::Descending => b.total_cmp(a),
        });

        Ok(pairs.into_iter().map(|(id, _)| id).collect())
    }

    fn sort(&mut self) -> TurnResult<()> {
        let sorted = Self::sorted_deque(
            self.queue.clone(),
            self.stat_domain,
            self.id,
            self.sort_order,
        )?;
        self.queue = sorted;
        Ok(())
    }

    pub fn new<I>(
        combatants: I,
        stat_domain: &'a dyn StatDomain<StatId = StatId>,
        stat_id: StatId,
        order: SortOrder,
    ) -> TurnResult<Self>
    where
        I: IntoIterator<Item = CombatantId>,
    {
        Ok(Self {
            id: stat_id,
            stat_domain,
            queue: Self::sorted_deque(combatants, stat_domain, stat_id, order)?,
            sort_order: order,
            current_turn: 0,
        })
    }
}
