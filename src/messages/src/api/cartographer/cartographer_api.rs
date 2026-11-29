use crate::api::cartographer::cartographer::{AdmiraltyMessageManager, CartographerChannelManager, CartographerMessageManager};


impl CartographerMessageManager for CartographerChannelManager {
    fn cartographer_to_admiralty_send(&self, message: CartographerToAdmiralty) -> CommsOutcome<CartographerToAdmiralty> {
        match self.admiralty_channel.outbox().try_send(message) {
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
        let inbox = self.admiralty_channel.inbox();
        match inbox.try_recv() {
            Ok(message) => CommsOutcome::Success(message),
            Err(TryRecvError::Disconnected) => {
                panic!("Channel from cartographer is disconnected. This should never happen.");
            }
            Err(TryRecvError::Empty) => match inbox.recv_timeout(Duration::from_secs(1)) {
                Ok(message) => CommsOutcome::Success(message),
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
