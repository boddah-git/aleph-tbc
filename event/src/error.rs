use std::error::Error;
use std::fmt::Display;

#[derive(Debug)]
pub enum EventError {
    EventRecordingAlreadyStarted,
    EventRecordingNotStarted,
    EventLimitExceeded,
    NoEventInFlight,
    UnexpectedEventId,
    HistoryClosed,
    HistoryGap { missed: usize },
}

impl Display for EventError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventError::EventRecordingAlreadyStarted => {
                write!(f, "Event recording has already started")
            }
            EventError::EventRecordingNotStarted => write!(f, "Event recording has not started"),
            EventError::EventLimitExceeded => write!(f, "Event limit exceeded"),
            EventError::NoEventInFlight => write!(f, "There is no event in flight"),
            EventError::UnexpectedEventId => {
                write!(f, "Event id does not match the event in flight")
            }
            EventError::HistoryClosed => {
                write!(f, "History is closed and has no more events to read")
            }
            EventError::HistoryGap { missed } => write!(
                f,
                "Reader fell behind the bounded history and missed {missed} event(s)"
            ),
        }
    }
}

impl Error for EventError {}
