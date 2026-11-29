use std::fmt::Debug;

use shared::ShipId;

use crate::{LogContext, Source};

/// A protocol message that can be logged.
///
/// The whole `Debug` output is written in the logs, so it must not reveal
/// secrets such as the generation seed or the turn mode.
pub trait Loggable: Debug {
    /// Stable name of the message, written in the `kind` field.
    fn kind(&self) -> &'static str;

    /// Optional extra data, written in the `details` field.
    fn details(&self) -> Option<String> {
        None
    }

    /// Writes the message at `DEBUG` level with the standard fields.
    fn log(&self, ctx: LogContext) {
        // Values shared by every arm: each field is named like its variable.
        let round = ctx.round;
        let ship = ctx.ship.map(|ship| ship.0);
        let dir = ctx.dir.as_str();
        let kind = self.kind();
        let details = self.details();

        // `tracing` needs a constant target, hence one arm per component.
        match ctx.source {
            Source::Admiralty => {
                tracing::debug!(target: "admiralty", round, ship, dir, kind, details, msg = ?self, "message");
            }
            Source::Chart => {
                tracing::debug!(target: "chart", round, ship, dir, kind, details, msg = ?self, "message");
            }
            Source::Cartographer => {
                tracing::debug!(target: "cartographer", round, ship, dir, kind, details, msg = ?self, "message");
            }
            Source::Ship(ShipId(0)) => {
                tracing::debug!(target: "ship::0", round, ship, dir, kind, details, msg = ?self, "message");
            }
            Source::Ship(ShipId(1)) => {
                tracing::debug!(target: "ship::1", round, ship, dir, kind, details, msg = ?self, "message");
            }
            Source::Ship(ShipId(2)) => {
                tracing::debug!(target: "ship::2", round, ship, dir, kind, details, msg = ?self, "message");
            }
            Source::Ship(ShipId(3)) => {
                tracing::debug!(target: "ship::3", round, ship, dir, kind, details, msg = ?self, "message");
            }
            Source::Ship(ShipId(4)) => {
                tracing::debug!(target: "ship::4", round, ship, dir, kind, details, msg = ?self, "message");
            }
            Source::Ship(ShipId(5)) => {
                tracing::debug!(target: "ship::5", round, ship, dir, kind, details, msg = ?self, "message");
            }
            Source::Ship(_) => {
                tracing::debug!(target: "ship::unknown", round, ship, dir, kind, details, msg = ?self, "message");
            }
        }
    }
}
