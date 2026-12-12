use std::fmt;

use logging::Loggable;
use shared::{Round, ShipId, TurnMode};
use views::{Event, SpectatorView};

use crate::messages::info_types::Relayed;

/// # Cartographer-to-Admiralty messages
///
/// Control messages sent by the Cartographer to the Admiralty.
/// This message type implements [`Send`].
///
/// `Debug` writes the `SetMode` variant without its mode, because the Protocol
/// forbids logging the turn mode.
#[derive(PartialEq, Clone)]
pub enum CartographerToAdmiralty {
    /// Pauses game execution.
    Pause,

    /// Resumes game execution after a pause.
    Resume,

    /// Advances the game by exactly one round, then pauses.
    Step,

    /// Changes the game scheduling mode.
    SetMode {
        /// Scheduling mode to activate.
        mode: TurnMode,
    },

    /// Changes the deadline for subsequent rounds.
    SetDeadline {
        /// New round deadline, in milliseconds.
        deadline_ms: u32,
    },

    /// Immediately expires the specified Ship's current turn.
    ///
    /// The expired turn is treated as though the Ship submitted `Action::Hold`.
    ExpireTurn {
        /// Identifier of the Ship whose turn must expire.
        ship: ShipId,
    },

    /// Requests a complete snapshot of the game state.
    Dump,
}

impl CartographerToAdmiralty {
    pub(crate) fn ship(&self) -> Option<ShipId> {
        match self {
            CartographerToAdmiralty::ExpireTurn { ship } => Some(*ship),
            _ => None,
        }
    }
}

impl fmt::Debug for CartographerToAdmiralty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CartographerToAdmiralty::Pause => f.write_str("Pause"),
            CartographerToAdmiralty::Resume => f.write_str("Resume"),
            CartographerToAdmiralty::Step => f.write_str("Step"),
            CartographerToAdmiralty::SetMode { .. } => f.debug_struct("SetMode").finish_non_exhaustive(),
            CartographerToAdmiralty::SetDeadline { deadline_ms } => {
                f.debug_struct("SetDeadline").field("deadline_ms", deadline_ms).finish()
            }
            CartographerToAdmiralty::ExpireTurn { ship } => f.debug_struct("ExpireTurn").field("ship", ship).finish(),
            CartographerToAdmiralty::Dump => f.write_str("Dump"),
        }
    }
}

impl Loggable for CartographerToAdmiralty {
    fn kind(&self) -> &'static str {
        match self {
            CartographerToAdmiralty::Pause => "Pause",
            CartographerToAdmiralty::Resume => "Resume",
            CartographerToAdmiralty::Step => "Step",
            CartographerToAdmiralty::SetMode { .. } => "SetMode",
            CartographerToAdmiralty::SetDeadline { .. } => "SetDeadline",
            CartographerToAdmiralty::ExpireTurn { .. } => "ExpireTurn",
            CartographerToAdmiralty::Dump => "Dump",
        }
    }
}

/// # Admiralty-to-Cartographer messages
///
/// State reports sent by the Admiralty to the Cartographer.
/// This message type implements [`Send`].
///
/// `Debug` leaves out the `mode` of `State`, because the Protocol forbids logging
/// the turn mode. It writes the number of letters in `letters` instead of their contents.
#[derive(PartialEq)]
pub enum AdmiraltyToCartographer {
    /// Reports the complete game state and events for a round.
    State {
        /// Round number associated with the reported state.
        round: Round,

        /// Complete, unfiltered view of the game state.
        state: SpectatorView,

        /// Events generated during the round.
        events: Vec<Event>,

        /// Current game scheduling mode.
        mode: TurnMode,

        /// Letters relayed between Ships during the round.
        letters: Vec<Relayed>,
    },
}

impl AdmiraltyToCartographer {
    pub(crate) fn round(&self) -> Round {
        let AdmiraltyToCartographer::State { round, .. } = self;
        *round
    }
}

impl fmt::Debug for AdmiraltyToCartographer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let AdmiraltyToCartographer::State {
            round,
            state,
            events,
            letters,
            ..
        } = self;
        f.debug_struct("State")
            .field("round", round)
            .field("state", state)
            .field("events", events)
            .field("letters", &letters.len())
            .finish_non_exhaustive()
    }
}

impl Loggable for AdmiraltyToCartographer {
    fn kind(&self) -> &'static str {
        match self {
            AdmiraltyToCartographer::State { .. } => "State",
        }
    }
}
