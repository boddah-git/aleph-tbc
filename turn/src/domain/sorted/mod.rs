use std::cmp::Ordering;

use aleph_core::ids::CombatantId;

use crate::{
    error::TurnError,
    interface::{TurnDomain, TurnResult},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    Ascending,
    Descending,
}

/// Returns the value a combatant is sorted by, or `None` if it is unknown.
pub type SortKey = Box<dyn Fn(CombatantId) -> Option<f64>>;

pub struct SortedTurnDomain {
    key: SortKey,
    sort_order: SortOrder,
    /// Everyone, in the order they joined. Used to break ties.
    joined: Vec<CombatantId>,
    /// The current round. `round[current]` is acting, everyone before it has acted.
    round: Vec<CombatantId>,
    current: usize,
}

impl SortedTurnDomain {
    pub fn new(
        combatants: impl IntoIterator<Item = CombatantId>,
        sort_order: SortOrder,
        key: impl Fn(CombatantId) -> Option<f64> + 'static,
    ) -> TurnResult<Self> {
        let mut domain = Self {
            key: Box::new(key),
            sort_order,
            joined: Vec::new(),
            round: Vec::new(),
            current: 0,
        };

        for combatant in combatants {
            if !domain.joined.contains(&combatant) {
                domain.joined.push(combatant);
            }
        }
        domain.round = domain.sorted(domain.joined.clone())?;

        Ok(domain)
    }

    /// Reorders those still waiting this round. Call it after a change that
    /// affects the key. The current turn and past turns stay as they are.
    pub fn resort(&mut self) -> TurnResult<()> {
        if self.round.is_empty() {
            return Ok(());
        }

        let done = &self.round[..=self.current];
        let waiting = self
            .joined
            .iter()
            .copied()
            .filter(|id| !done.contains(id))
            .collect();
        let waiting = self.sorted(waiting)?;

        self.round.truncate(self.current + 1);
        self.round.extend(waiting);
        Ok(())
    }

    /// Stable sort, so ties keep the order of `combatants`.
    fn sorted(&self, combatants: Vec<CombatantId>) -> TurnResult<Vec<CombatantId>> {
        let mut keyed = combatants
            .into_iter()
            .map(|id| {
                (self.key)(id)
                    .map(|key| (id, key))
                    .ok_or(TurnError::CombatantNotFound(id))
            })
            .collect::<TurnResult<Vec<_>>>()?;

        keyed.sort_by(|(_, a), (_, b)| -> Ordering {
            match self.sort_order {
                SortOrder::Ascending => a.total_cmp(b),
                SortOrder::Descending => b.total_cmp(a),
            }
        });

        Ok(keyed.into_iter().map(|(id, _)| id).collect())
    }
}

impl TurnDomain for SortedTurnDomain {
    fn peek_current(&self) -> TurnResult<CombatantId> {
        self.round
            .get(self.current)
            .copied()
            .ok_or(TurnError::NoCombatants)
    }

    fn next(&mut self) -> TurnResult<()> {
        if self.round.is_empty() {
            return Err(TurnError::NoCombatants);
        }

        if self.current + 1 < self.round.len() {
            self.current += 1;
        } else {
            // Sort before moving, so an error leaves the turn where it was.
            self.round = self.sorted(self.joined.clone())?;
            self.current = 0;
        }

        Ok(())
    }

    /// Starts at the current combatant and wraps around to those who have acted.
    fn iter(&self) -> impl Iterator<Item = CombatantId> {
        let (acted, rest) = self.round.split_at(self.current);
        rest.iter().chain(acted).copied()
    }

    fn add_combatant(&mut self, combatant: CombatantId) -> TurnResult<()> {
        if self.joined.contains(&combatant) {
            return Ok(());
        }
        if (self.key)(combatant).is_none() {
            return Err(TurnError::CombatantNotFound(combatant));
        }

        self.joined.push(combatant);
        if self.round.is_empty() {
            self.round.push(combatant);
            return Ok(());
        }

        let result = self.resort();
        if result.is_err() {
            self.joined.pop();
        }
        result
    }
}
