use std::any::{Any, TypeId};
use std::collections::VecDeque;
use std::num::NonZeroUsize;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use getset::CopyGetters;

pub type EventId = u64;

#[derive(Debug, Clone, CopyGetters)]
pub struct EventRecord {
    #[getset(get_copy = "pub")]
    id: EventId,

    #[getset(get_copy = "pub")]
    event_type: TypeId,

    #[getset(get_copy = "pub")]
    cause: Option<EventId>,

    #[getset(get_copy = "pub")]
    root: EventId,

    #[getset(get_copy = "pub")]
    depth: u32,

    event: Arc<dyn Any + Send + Sync>,
}

impl EventRecord {
    pub(crate) fn new<T: Any + Send + Sync>(
        id: EventId,
        cause: Option<EventId>,
        root: EventId,
        depth: u32,
        event: T,
    ) -> Self {
        Self {
            id,
            event_type: TypeId::of::<T>(),
            cause,
            root,
            depth,
            event: Arc::new(event),
        }
    }

    pub fn downcast_ref<T: Any>(&self) -> Option<&T> {
        self.event.downcast_ref::<T>()
    }

    pub fn is<T: Any>(&self) -> bool {
        self.event_type == TypeId::of::<T>()
    }
}

#[derive(Debug)]
pub(crate) struct HistoryState {
    pub(crate) records: VecDeque<EventRecord>,
    pub(crate) first_position: usize,
    pub(crate) capacity: NonZeroUsize,
    pub(crate) closed: bool,
}

#[derive(Debug)]
pub(crate) struct HistoryLog {
    pub(crate) state: Mutex<HistoryState>,
    pub(crate) appended: Condvar,
}

impl HistoryLog {
    pub(crate) fn new(capacity: NonZeroUsize) -> Self {
        Self {
            state: Mutex::new(HistoryState {
                records: VecDeque::new(),
                first_position: 0,
                capacity,
                closed: false,
            }),
            appended: Condvar::new(),
        }
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, HistoryState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
