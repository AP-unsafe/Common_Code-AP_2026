use std::time::Duration;

use crossbeam_channel::{RecvTimeoutError, TryRecvError, TrySendError};
use geometry::Map;

use crate::{
    api::{
        CommsOutcome,
        ship::ship::{ShipChannelManager, ShipMessageManager},
    },
    messages::message_types::{AdmiraltyToShip, ShipToAdmiralty},
};

impl<T: Map + Clone + PartialEq + Eq> ShipMessageManager<T> for ShipChannelManager<T> {
    fn ship_to_admiralty_send(&self, message: ShipToAdmiralty) -> CommsOutcome<ShipToAdmiralty> {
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

    fn admiralty_to_ship_receive(&self) -> CommsOutcome<AdmiraltyToShip<T>> {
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
