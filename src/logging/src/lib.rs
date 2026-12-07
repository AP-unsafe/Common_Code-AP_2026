//! Shared logging facade of the project, built on `tracing`.

//! Do not change these
#![deny(unsafe_code)]
#![deny(clippy::pedantic)]
#![deny(missing_docs)]

mod context;
mod events;
mod init;
mod loggable;
mod scope;
mod target;

pub use context::{Dir, Fields, LogContext, Source};
pub use events::{error, info, relayed, trace, warn};
pub use init::{InitError, init, init_with};
pub use loggable::Loggable;
pub use scope::{GameScope, RoundScope, ShipRound};

#[cfg(test)]
mod tests;
