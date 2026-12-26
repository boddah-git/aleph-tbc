use std::any::Any;

use crate::{
    error::EventError,
    model::{EventId, EventRecord},
};

pub type EventResult<T> = Result<T, EventError>;

/// A queue of pending events. The front one is "in flight" until acknowledged,
/// and only acknowledged events become visible to readers.
pub trait EventBus {
    /// Queues a new root event and returns its id.
    fn emit<T: Any + Send + Sync>(&mut self, event: T) -> EventId;
    /// Queues an event caused by the one in flight.
    ///
    /// # Errors
    ///
    /// `NoEventInFlight` if the queue is empty, `EventLimitExceeded` if the chain
    /// would get deeper than the bus allows. The limit doesn't cover new root
    /// events created with [`EventBus::emit`].
    fn emit_child<T: Any + Send + Sync>(&mut self, event: T) -> EventResult<EventId>;

    /// The event in flight, if any.
    fn peek(&self) -> Option<&EventRecord>;
    /// Commits the event in flight to the history.
    ///
    /// # Errors
    ///
    /// `NoEventInFlight` if the queue is empty, `UnexpectedEventId` if `id` isn't
    /// the event in flight.
    fn acknowledge(&mut self, id: EventId) -> EventResult<()>;
}

/// Reads committed events at its own pace, for example for animations or UI.
pub trait EventReader {
    /// Returns all unread events without blocking. The batch may be empty.
    ///
    /// # Errors
    ///
    /// `HistoryGap` if events were evicted before being read. The reader then
    /// skips to the oldest retained one, so reading again succeeds.
    fn try_read(&mut self) -> EventResult<Vec<EventRecord>>;
    /// Like [`EventReader::try_read`], but waits for an event if there is none.
    ///
    /// Call this from a different thread than the one that owns the bus: on the
    /// same thread it would wait forever.
    ///
    /// # Errors
    ///
    /// `HistoryGap` as above, or `HistoryClosed` once the bus is dropped and
    /// everything has been read.
    fn read(&mut self) -> EventResult<Vec<EventRecord>>;
}
