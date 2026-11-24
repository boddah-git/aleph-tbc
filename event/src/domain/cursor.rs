use std::sync::{Arc, PoisonError};

use getset::CopyGetters;

use crate::{
    error::EventError,
    interface::{EventReader, EventResult},
    model::{EventRecord, HistoryLog, HistoryState},
};

#[derive(Debug, Clone, CopyGetters)]
pub struct HistoryCursor {
    pub(crate) log: Arc<HistoryLog>,
    #[getset(get_copy = "pub")]
    pub(crate) position: usize,
}

impl HistoryCursor {
    /// Copies out everything this cursor has not seen. Records are `Arc`-backed,
    /// so the lock is held only for cheap clones. If the cursor fell behind the
    /// window, it is moved to the oldest retained event and the gap is reported.
    fn take_unseen(&mut self, state: &HistoryState) -> EventResult<Vec<EventRecord>> {
        if self.position < state.first_position {
            let missed = state.first_position - self.position;
            self.position = state.first_position;
            return Err(EventError::HistoryGap { missed });
        }
        let skip = self.position - state.first_position;
        let batch: Vec<EventRecord> = state.records.iter().skip(skip).cloned().collect();
        self.position = state.first_position + state.records.len();
        Ok(batch)
    }
}

impl EventReader for HistoryCursor {
    fn try_read(&mut self) -> EventResult<Vec<EventRecord>> {
        let log = Arc::clone(&self.log);
        let state = log.lock();
        self.take_unseen(&state)
    }

    fn read(&mut self) -> EventResult<Vec<EventRecord>> {
        let log = Arc::clone(&self.log);
        let mut state = log.lock();
        loop {
            let end = state.first_position + state.records.len();
            if self.position < state.first_position || end > self.position {
                return self.take_unseen(&state);
            }
            if state.closed {
                return Err(EventError::HistoryClosed);
            }
            state = log
                .appended
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}
