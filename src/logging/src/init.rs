use std::error::Error;

use tracing_subscriber::EnvFilter;

/// Reason why [`init`] failed.
pub type InitError = Box<dyn Error + Send + Sync>;

/// Installs the global subscriber, which writes JSON lines on `stderr`.
///
/// The filter is read from `RUST_LOG`; `default_filter` is used when that
/// variable is missing or invalid. Only the final binary should call this,
/// once, before spawning any thread.
///
/// # Errors
///
/// Returns an error if `default_filter` is needed and invalid, or if a global
/// subscriber is already installed.
pub fn init(default_filter: &str) -> Result<(), InitError> {
    let filter = EnvFilter::try_from_default_env().or_else(|_| EnvFilter::try_new(default_filter))?;
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init()
}
