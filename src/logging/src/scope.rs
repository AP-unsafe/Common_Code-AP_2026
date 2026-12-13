//! Spans and wide events.

use shared::{Round, ShipId};
use tracing::Span;
use tracing::field::Empty;
use tracing::span::EnteredSpan;

use crate::target::with_target;
use crate::{Fields, LogContext, info, warn};

#[derive(Clone, Copy, Default)]
struct Counters {
    accepted: u32,
    rejected: u32,
    missed: u32,
    sunk: u32,
}

/// Totals of a whole game, written as one `INFO` event when dropped.
#[derive(Default)]
pub struct GameScope {
    rounds: u32,
    totals: Counters,
}

impl GameScope {
    /// Starts counting a game.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the Admiralty span of round `n`, written as the `round` field.
    ///
    /// The round closes, and its summary line is written, when the returned
    /// [`RoundScope`] is dropped: keep it in a variable for the whole round.
    #[must_use = "the round closes as soon as the RoundScope is dropped"]
    pub fn round(&mut self, n: Round) -> RoundScope<'_> {
        let span = tracing::info_span!(
            target: "admiralty",
            "round",
            round = n,
            accepted = Empty,
            rejected = Empty,
            missed = Empty,
            sunk = Empty
        );
        RoundScope {
            game: self,
            counters: Counters::default(),
            span: span.entered(),
        }
    }
}

impl Drop for GameScope {
    fn drop(&mut self) {
        let Counters {
            accepted,
            rejected,
            missed,
            sunk,
        } = self.totals;
        tracing::info!(
            target: "admiralty",
            rounds = self.rounds,
            accepted,
            rejected,
            missed,
            sunk,
            "game summary"
        );
    }
}

/// The open round of the Admiralty. When dropped, writes its counters on the
/// span and closes it: that line is the wide event of the round.
pub struct RoundScope<'a> {
    game: &'a mut GameScope,
    counters: Counters,
    span: EnteredSpan,
}

impl RoundScope<'_> {
    /// Counts an accepted submission.
    pub fn accepted(&mut self) {
        self.counters.accepted += 1;
    }

    /// Counts a rejection and writes it at `WARN`.
    pub fn rejected(&mut self, ctx: LogContext, fields: Fields) {
        self.counters.rejected += 1;
        warn(ctx, fields, "rejected");
    }

    /// Counts a missed deadline and writes it at `WARN`.
    pub fn deadline_missed(&mut self, ctx: LogContext) {
        self.counters.missed += 1;
        warn(ctx, Fields::default(), "deadline missed");
    }

    /// Counts a sunk ship and writes it at `INFO`.
    pub fn sunk(&mut self, ctx: LogContext, fields: Fields) {
        self.counters.sunk += 1;
        info(ctx, fields, "ship sunk");
    }
}

impl Drop for RoundScope<'_> {
    fn drop(&mut self) {
        let Counters {
            accepted,
            rejected,
            missed,
            sunk,
        } = self.counters;
        self.span.record("accepted", accepted);
        self.span.record("rejected", rejected);
        self.span.record("missed", missed);
        self.span.record("sunk", sunk);

        self.game.rounds += 1;
        self.game.totals.accepted += accepted;
        self.game.totals.rejected += rejected;
        self.game.totals.missed += missed;
        self.game.totals.sunk += sunk;
    }
}

/// The round of a ship.
///
/// It is `Send` and `Sync`: it can be a field of a ship that is built on one
/// thread and run on another. Events carry the round number only while a guard
/// returned by [`ShipRound::enter`] is alive. The span closes, writing its
/// summary line, when the `ShipRound` and all its guards are dropped.
pub struct ShipRound {
    span: Span,
}

impl ShipRound {
    /// Creates the span of round `n` of `ship`, written as the `round` field,
    /// without entering it.
    ///
    /// The span has no parent: a new round never nests in the previous one,
    /// even when the previous one is still entered. A `ShipRound` created
    /// before [`crate::init`] writes nothing.
    #[must_use]
    pub fn new(ship: ShipId, n: Round) -> Self {
        let span = with_target!(Source::Ship(ship), info_span!(parent: None, "round", round = n));
        ShipRound { span }
    }

    /// Enters the round on the current thread, until the returned guard is dropped.
    ///
    /// The guard owns its own handle to the span, so `self` can still be
    /// borrowed mutably while it is alive. The guard is not `Send`: keep it in a
    /// local variable, not in a field.
    pub fn enter(&self) -> EnteredSpan {
        self.span.clone().entered()
    }
}
