use crossbeam_channel::{RecvError, TryRecvError, TrySendError};
use logging::{Dir, Fields, Loggable, Source, warn};

use crate::{
    api::{
        cartographer::cartographer_definitions::{CartographerChannelManager, CartographerMessageManager},
        log_context,
        ship::CommsOutcome,
    },
    messages::message_types::{AdmiraltyToCartographer, CartographerToAdmiralty},
};

impl CartographerChannelManager {
    fn received(message: AdmiraltyToCartographer) -> CommsOutcome<AdmiraltyToCartographer> {
        message.log(log_context(
            Source::Cartographer,
            Dir::Recv,
            Some(message.round()),
            None,
        ));
        CommsOutcome::Success(Some(message))
    }

    fn admiralty_disconnected() -> CommsOutcome<AdmiraltyToCartographer> {
        warn(
            log_context(Source::Cartographer, Dir::Recv, None, None),
            Fields::default(),
            "Channel from admiralty is disconnected.",
        );
        CommsOutcome::NonExistent
    }
}

impl CartographerMessageManager for CartographerChannelManager {
    fn send_to_admiralty(&self, message: CartographerToAdmiralty) -> CommsOutcome<CartographerToAdmiralty> {
        let ctx = log_context(Source::Cartographer, Dir::Send, None, message.ship());
        message.log(ctx);
        match self.admiralty_channel.tx.try_send(message) {
            Ok(()) => CommsOutcome::Success(None),
            Err(TrySendError::Full(_)) => {
                warn(ctx, Fields::default(), "Channel to admiralty is full. Message dropped.");
                CommsOutcome::Full
            }
            Err(TrySendError::Disconnected(_)) => {
                warn(ctx, Fields::default(), "Channel to admiralty is disconnected.");
                CommsOutcome::NonExistent
            }
        }
    }

    fn try_receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToCartographer> {
        match self.admiralty_channel.rx.try_recv() {
            Ok(message) => Self::received(message),
            Err(TryRecvError::Empty) => CommsOutcome::Success(None),
            Err(TryRecvError::Disconnected) => Self::admiralty_disconnected(),
        }
    }

    fn wait_receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToCartographer> {
        match self.admiralty_channel.rx.recv() {
            Ok(message) => Self::received(message),
            Err(RecvError) => Self::admiralty_disconnected(),
        }
    }
}
