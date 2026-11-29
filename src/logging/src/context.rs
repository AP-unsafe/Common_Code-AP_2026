use shared::{Round, ShipId};

/// Who writes the log, used to choose the `tracing` target
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The referee, logs as `admiralty`
    Admiralty,
    /// The game rules, logs as `chart`
    Chart,
    /// The spectator, logs as `cartographer`
    Cartographer,
    /// A ship, logs as `ship::<id>`, or `ship::unknown` if the id is not 0..=5
    Ship(ShipId),
}

/// Whether the logging component sent or received the message
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    /// Message sent
    Send,
    /// Message received
    Recv,
}

impl Dir {
    /// Returns `send` or `recv`, the value of the `dir` field
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Dir::Send => "send",
            Dir::Recv => "recv",
        }
    }
}

/// Information added to every message log
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogContext {
    /// Who writes the log
    pub source: Source,
    /// Current round, `None` if there is none
    pub round: Option<Round>,
    /// Sent or received
    pub dir: Dir,
    /// Ship involved, if any
    pub ship: Option<ShipId>,
}
