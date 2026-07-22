use std::error::Error;
use std::fmt::Display;

#[derive(Debug)]
pub enum EventError {
    EventRecordingAlreadyStarted,
    EventRecordingNotStarted,
}

impl Display for EventError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventError::EventRecordingAlreadyStarted => {
                return write!(f, "Event recording has already started");
            }
            EventError::EventRecordingNotStarted => write!(f, "Event recording has not started"),
        }
    }
}

impl Error for EventError {}
pub type EventResult<T> = Result<T, EventError>;
