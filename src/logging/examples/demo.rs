//! Run with:
//! - Default (all debug logs): `cargo run -p ap-2026-common-code-logging --example demo`
//! - Only ships: `RUST_LOG=off,ship=debug cargo run -p ap-2026-common-code-logging --example demo`
//! - Only Admiralty: `RUST_LOG=off,admiralty=debug cargo run -p ap-2026-common-code-logging --example demo`
//! - Info and above (prints nothing, as messages are `DEBUG`): `RUST_LOG=info cargo run -p ap-2026-common-code-logging --example demo`

use ap_2026_common_code_logging::{Dir, InitError, LogContext, Loggable, Source, init};
use shared::ShipId;

/// Temporary placeholder for a protocol message while `messages` is still empty
#[derive(Debug)]
struct Submit {
    /// Action name printed via `Debug`
    #[expect(dead_code, reason = "read only through `Debug`")]
    action: &'static str,
}

impl Loggable for Submit {
    fn kind(&self) -> &'static str {
        "Submit"
    }
}

fn main() -> Result<(), InitError> {
    // Enable logging up to debug level
    init("debug")?;

    let ship = ShipId(3);
    let message = Submit { action: "Move" };

    // Ship 3 logs sending the message
    message.log(LogContext {
        source: Source::Ship(ship),
        round: Some(12),
        dir: Dir::Send,
        ship: Some(ship),
    });

    // Admiralty logs receiving the same message
    message.log(LogContext {
        source: Source::Admiralty,
        round: Some(12),
        dir: Dir::Recv,
        ship: Some(ship),
    });

    Ok(())
}
