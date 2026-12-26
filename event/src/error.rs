use thiserror::Error;

#[derive(Debug, Error)]
pub enum EventError {
    #[error("Event limit exceeded")]
    EventLimitExceeded,
    #[error("There is no event in flight")]
    NoEventInFlight,
    #[error("Event id does not match the event in flight")]
    UnexpectedEventId,
    #[error("History is closed and has no more events to read")]
    HistoryClosed,
    #[error("Reader fell behind the bounded history and missed {missed} event(s)")]
    HistoryGap { missed: usize },
}
