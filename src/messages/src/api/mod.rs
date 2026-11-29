pub mod admiralty;
pub mod cartographer;
pub mod ship;

/// Result of a communication operation.
#[derive(Debug)]
pub enum CommsOutcome<T> {
    /// Operation completed successfully.
    Success(Option<T>),
    /// Destination channel is full.
    Full,
    /// No message was received before the deadline.
    TimeOut,
    /// The endpoint does not exist or is disconnected.
    NonExistent,
}
