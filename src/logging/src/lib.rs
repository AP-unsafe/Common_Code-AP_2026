//! Shared logging facade of the project, built on `tracing`.

//! Do not change these
#![deny(unsafe_code)]
#![deny(clippy::pedantic)]
#![deny(missing_docs)]

mod context;
mod init;
mod loggable;

pub use context::{Dir, LogContext, Source};
pub use init::{InitError, init, init_with};
pub use loggable::Loggable;
