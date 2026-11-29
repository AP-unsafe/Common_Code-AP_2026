use std::time::Duration;

use crossbeam_channel::{RecvTimeoutError, TryRecvError, TrySendError};

use crate::{
    api::{
        CommsOutcome,
        cartographer::cartographer::{CartographerChannelManager, CartographerMessageManager},
    },
    messages::message_types::{AdmiraltyToCartographer, CartographerToAdmiralty},
};

impl CartographerMessageManager for CartographerChannelManager {
    fn cartographer_to_admiralty_send(
        &self,
        message: CartographerToAdmiralty,
    ) -> CommsOutcome<CartographerToAdmiralty> {
        match self.admiralty_channel().tx.try_send(message) {
            Ok(_) => CommsOutcome::Success(None),
            Err(TrySendError::Full(_)) => {
                println!("Channel to cartographer is full. Message dropped.");
                CommsOutcome::Full
            }
            Err(TrySendError::Disconnected(_)) => {
                panic!("Channel to cartographer is disconnected. This should never happen.");
            }
        }
    }

    fn admiralty_to_cartographer_receive(&self) -> CommsOutcome<AdmiraltyToCartographer> {
        match self.admiralty_channel().rx.try_recv() {
            Ok(message) => CommsOutcome::Success(Some(message)),
            Err(TryRecvError::Disconnected) => {
                panic!("Channel from cartographer is disconnected. This should never happen.");
            }
            Err(TryRecvError::Empty) => match self.admiralty_channel().rx.recv_timeout(Duration::from_secs(1)) {
                Ok(message) => CommsOutcome::Success(Some(message)),
                Err(RecvTimeoutError::Timeout) => {
                    panic!("Message from cartographer was not received within 1s.");
                }
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("Channel from cartographer is disconnected. This should never happen.");
                }
            },
        }
    }
}
