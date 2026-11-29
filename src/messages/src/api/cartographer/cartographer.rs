use crate::{channels::CartographerToAdmiraltyChannel, messages::{AdmiraltyToCartographer, CartographerToAdmiralty}};

#[allow(unused)]
pub struct CartographerChannelManager {
    /// A channel that allows the Admiralty to communicate with the Cartographer.
    admiralty_channel: CartographerToAdmiraltyChannel,

    /// Maximum time (_milliseconds_) allowed for a ship to respond to a message from the Admiralty.
    response_deadline: u64,

    /// Maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    channel_capacity: usize,
}

/// Trait that defines helper functions for entities that have to manage messages from/to the Cartographer
#[allow(unused)]
pub trait CartographerMessageManager {

    fn cartographer_to_admiralty_send(&self, message: CartographerToAdmiralty) -> CommsOutcome<CartographerToAdmiralty>;

    fn admiralty_to_cartographer_receive(&self) -> CommsOutcome<AdmiraltyToCartographer>;
}
