use crossbeam_channel::{RecvError, RecvTimeoutError, TryRecvError, TrySendError};
use geometry::Map;
use logging::{Dir, Fields, LogContext, Loggable, Source, warn};
use shared::ShipId;
use std::time::Instant;

use crate::{
    api::{
        admiralty::{AdmiraltyChannelManager, OpenRound, admirality_definitions::AdmiraltyMessageManager},
        log_context,
    },
    messages::{
        communication_utils::CommsOutcome,
        message_types::{AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty},
    },
};

impl<T: Map + Clone + PartialEq + Send> AdmiraltyMessageManager<T> for AdmiraltyChannelManager<T> {
    fn send_to_ship(&mut self, ship_id: ShipId, message: AdmiraltyToShip<T>) -> CommsOutcome<AdmiraltyToShip<T>> {
        let ctx = log_context(Source::Admiralty, Dir::Send, message.round(), Some(ship_id));
        if let Some(channel) = self.ship_channels.get(&ship_id) {
            message.log(ctx);
            let open_round = OpenRound::starting_now(&message);
            if open_round.is_some() && !channel.tx.is_full() {
                for _ in 0..channel.rx.len() {
                    if channel.rx.try_recv().is_err() {
                        break;
                    }
                }
            }
            match channel.tx.try_send(message) {
                Ok(()) => {
                    if let Some(open_round) = open_round {
                        self.open_rounds.insert(ship_id, open_round);
                    }
                    CommsOutcome::Success(None)
                }
                Err(TrySendError::Full(_)) => {
                    warn(ctx, Fields::default(), "Channel to ship is full. Message dropped.");
                    CommsOutcome::Full
                }
                Err(TrySendError::Disconnected(_)) => {
                    warn(ctx, Fields::default(), "Channel to ship is disconnected.");
                    self.remove_ship(ship_id);
                    CommsOutcome::NonExistent
                }
            }
        } else {
            warn(
                ctx,
                Fields::default(),
                "Tried to send message to a ship with a non-existing id.",
            );
            CommsOutcome::NonExistent
        }
    }

    fn receive_from_ship(&mut self, ship_id: ShipId) -> CommsOutcome<ShipToAdmiralty> {
        let ctx = log_context(Source::Admiralty, Dir::Recv, None, Some(ship_id));
        let Some(channel) = self.ship_channels.get(&ship_id) else {
            warn(
                ctx,
                Fields::default(),
                "Tried to receive message from a ship with a non-existing id.",
            );
            return CommsOutcome::NonExistent;
        };
        let open_round = self.open_rounds.remove(&ship_id);
        let deadline = open_round.map_or_else(Instant::now, |open_round| open_round.deadline);

        let is_open_round = |message: &ShipToAdmiralty| {
            let ShipToAdmiralty::Submit { round, .. } = message;
            open_round.is_some_and(|open_round| open_round.round == *round)
        };
        let mut discarded = 0_usize;
        let outcome = 'receive: {
            while Instant::now() < deadline {
                match channel.rx.recv_deadline(deadline) {
                    Ok(message) if is_open_round(&message) => break 'receive CommsOutcome::Success(Some(message)),
                    Ok(_) => discarded += 1,
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => break 'receive CommsOutcome::NonExistent,
                }
            }
            for _ in 0..=channel.rx.len() {
                match channel.rx.try_recv() {
                    Ok(message) if is_open_round(&message) => break 'receive CommsOutcome::Success(Some(message)),
                    Ok(_) => discarded += 1,
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => break 'receive CommsOutcome::NonExistent,
                }
            }
            CommsOutcome::TimeOut
        };

        let ctx = log_context(
            Source::Admiralty,
            Dir::Recv,
            open_round.map(|open_round| open_round.round),
            Some(ship_id),
        );
        if discarded > 0 {
            warn(
                ctx,
                Fields::default(),
                format!("Discarded {discarded} submissions that were not for the open round."),
            );
        }
        match &outcome {
            CommsOutcome::Success(Some(message)) => message.log(ctx),
            CommsOutcome::NonExistent => {
                warn(ctx, Fields::default(), "Channel from ship is disconnected.");
                self.remove_ship(ship_id);
            }
            _ => {}
        }
        outcome
    }

    fn send_to_cartographer(&mut self, message: AdmiraltyToCartographer) -> CommsOutcome<AdmiraltyToCartographer> {
        let Some(channel) = &self.cartographer_channel else {
            return CommsOutcome::NonExistent;
        };
        let ctx = log_context(Source::Admiralty, Dir::Send, Some(message.round()), None);
        message.log(ctx);
        match channel.tx.try_send(message) {
            Ok(()) => CommsOutcome::Success(None),
            Err(TrySendError::Full(_)) => {
                warn(
                    ctx,
                    Fields::default(),
                    "Channel to cartographer is full. Message dropped.",
                );
                CommsOutcome::Full
            }
            Err(TrySendError::Disconnected(_)) => self.disconnect_cartographer(ctx),
        }
    }

    fn try_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty> {
        let Some(channel) = &self.cartographer_channel else {
            return CommsOutcome::NonExistent;
        };
        match channel.rx.try_recv() {
            Ok(message) => Self::received_from_cartographer(message),
            Err(TryRecvError::Empty) => CommsOutcome::Success(None),
            Err(TryRecvError::Disconnected) => {
                self.disconnect_cartographer(log_context(Source::Admiralty, Dir::Recv, None, None))
            }
        }
    }

    fn wait_receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty> {
        let Some(channel) = &self.cartographer_channel else {
            return CommsOutcome::NonExistent;
        };
        match channel.rx.recv() {
            Ok(message) => Self::received_from_cartographer(message),
            Err(RecvError) => self.disconnect_cartographer(log_context(Source::Admiralty, Dir::Recv, None, None)),
        }
    }
}

impl<T: Map + Clone + PartialEq + Send> AdmiraltyChannelManager<T> {
    fn received_from_cartographer(message: CartographerToAdmiralty) -> CommsOutcome<CartographerToAdmiralty> {
        message.log(log_context(Source::Admiralty, Dir::Recv, None, message.ship()));
        CommsOutcome::Success(Some(message))
    }

    fn disconnect_cartographer<M>(&mut self, ctx: LogContext) -> CommsOutcome<M> {
        warn(
            ctx,
            Fields::default(),
            "Channel to cartographer is disconnected. The game continues without it.",
        );
        self.cartographer_channel = None;
        CommsOutcome::NonExistent
    }
}
