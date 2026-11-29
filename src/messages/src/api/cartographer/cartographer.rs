use crate::{
    api::CommsOutcome,
    channels::CartographerToAdmiraltyChannel,
    messages::message_types::{AdmiraltyToCartographer, CartographerToAdmiralty},
};

#[allow(unused)]
pub struct CartographerChannelManager {
    /// A channel that allows the Admiralty to communicate with the Cartographer.
    admiralty_channel: CartographerToAdmiraltyChannel,

    /// Maximum time (_milliseconds_) allowed for a ship to respond to a message from the Admiralty.
    response_deadline: u64,

    /// Maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    channel_capacity: usize,
}

impl CartographerChannelManager {
    pub fn admiralty_channel(&self) -> &CartographerToAdmiraltyChannel {
        &self.admiralty_channel
    }

    pub fn new(
        response_deadline: u64,
        channel_capacity: usize,
        admiralty_channel: CartographerToAdmiraltyChannel,
    ) -> Self {
        Self {
            admiralty_channel,
            response_deadline,
            channel_capacity,
        }
    }

    pub fn get_response_deadline(&self) -> u64 {
        self.response_deadline
    }

    pub fn get_channel_capacity(&self) -> usize {
        self.channel_capacity
    }

    pub fn set_response_deadline(&mut self, response_deadline: u64) {
        self.response_deadline = response_deadline;
    }

    pub fn set_channel_capacity(&mut self, channel_capacity: usize) {
        self.channel_capacity = channel_capacity;
    }
}

/// Trait that defines helper functions for entities that have to manage messages from/to the Cartographer
#[allow(unused)]
pub trait CartographerMessageManager {
    fn cartographer_to_admiralty_send(&self, message: CartographerToAdmiralty)
    -> CommsOutcome<CartographerToAdmiralty>;

    fn admiralty_to_cartographer_receive(&self) -> CommsOutcome<AdmiraltyToCartographer>;
}
