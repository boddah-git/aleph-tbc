use std::any::Any;
use std::collections::VecDeque;
use std::num::NonZeroUsize;
use std::sync::Arc;

mod cursor;

pub use cursor::HistoryCursor;

use crate::error::EventError;
use crate::interface::{EventBus, EventResult};
use crate::model::{EventId, EventRecord, HistoryLog};

pub const DEFAULT_HISTORY_CAPACITY: NonZeroUsize = match NonZeroUsize::new(4096) {
    Some(capacity) => capacity,
    None => panic!("default history capacity must be non-zero"),
};

/// How many generations of child events a root event may spawn by default.
pub const DEFAULT_MAX_DEPTH: u32 = 64;

#[derive(Debug)]
pub struct EventDomain {
    pending: VecDeque<EventRecord>,
    history: Arc<HistoryLog>,
    next_id: EventId,
    max_depth: u32,
}

impl Default for EventDomain {
    fn default() -> Self {
        Self::new()
    }
}

impl EventDomain {
    pub fn new() -> Self {
        Self::with_history_capacity(DEFAULT_HISTORY_CAPACITY)
    }

    pub fn with_history_capacity(capacity: NonZeroUsize) -> Self {
        Self {
            pending: VecDeque::new(),
            history: Arc::new(HistoryLog::new(capacity)),
            next_id: 0,
            max_depth: DEFAULT_MAX_DEPTH,
        }
    }

    /// Sets the deepest child event that [`EventBus::emit_child`] accepts.
    pub fn with_max_depth(mut self, max_depth: u32) -> Self {
        self.max_depth = max_depth;
        self
    }

    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    /// Number of committed events currently retained (at most the capacity).
    pub fn history_len(&self) -> usize {
        self.history.lock().records.len()
    }

    /// Total number of events ever committed, including evicted ones.
    pub fn committed_len(&self) -> usize {
        let state = self.history.lock();
        state.first_position + state.records.len()
    }

    pub fn history_capacity(&self) -> NonZeroUsize {
        self.history.lock().capacity
    }

    /// A reader positioned at the oldest retained event.
    pub fn reader(&self) -> HistoryCursor {
        HistoryCursor {
            log: Arc::clone(&self.history),
            position: self.history.lock().first_position,
        }
    }

    /// A reader positioned at the current end of the history (only future events).
    pub fn reader_at_end(&self) -> HistoryCursor {
        HistoryCursor {
            log: Arc::clone(&self.history),
            position: self.committed_len(),
        }
    }

    /// Queues an event caused by an already committed one. Unlike
    /// [`EventBus::emit_child`] this enforces no depth limit, so the caller
    /// has to stop runaway chains.
    pub fn emit_caused_by<T: Any + Send + Sync>(
        &mut self,
        cause: &EventRecord,
        event: T,
    ) -> EventId {
        let id = self.allocate_id();
        let depth = cause.depth().saturating_add(1);
        self.pending.push_back(EventRecord::new(
            id,
            Some(cause.id()),
            cause.root(),
            depth,
            event,
        ));
        id
    }

    fn allocate_id(&mut self) -> EventId {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

impl Drop for EventDomain {
    fn drop(&mut self) {
        self.history.lock().closed = true;
        self.history.appended.notify_all();
    }
}

impl EventBus for EventDomain {
    fn emit<T: Any + Send + Sync>(&mut self, event: T) -> EventId {
        let id = self.allocate_id();
        self.pending
            .push_back(EventRecord::new(id, None, id, 0, event));
        id
    }

    fn emit_child<T: Any + Send + Sync>(&mut self, event: T) -> EventResult<EventId> {
        let parent = self.pending.front().ok_or(EventError::NoEventInFlight)?;
        let (cause, root, depth) = (parent.id(), parent.root(), parent.depth().saturating_add(1));
        if depth > self.max_depth {
            return Err(EventError::EventLimitExceeded);
        }
        let id = self.allocate_id();
        self.pending
            .push_back(EventRecord::new(id, Some(cause), root, depth, event));
        Ok(id)
    }

    fn peek(&self) -> Option<&EventRecord> {
        self.pending.front()
    }

    fn acknowledge(&mut self, id: EventId) -> EventResult<()> {
        let in_flight = self.pending.front().ok_or(EventError::NoEventInFlight)?;
        if in_flight.id() != id {
            return Err(EventError::UnexpectedEventId);
        }
        if let Some(record) = self.pending.pop_front() {
            let mut state = self.history.lock();
            if state.records.len() == state.capacity.get() {
                state.records.pop_front();
                state.first_position += 1;
            }
            state.records.push_back(record);
            drop(state);
            self.history.appended.notify_all();
        }
        Ok(())
    }
}
