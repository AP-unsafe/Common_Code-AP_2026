use geometry::Map;

use crate::{
    channels::ShipToAdmiraltyChannel,
    messages::message_types::{AdmiraltyToShip, ShipToAdmiralty},
};

pub use crate::channels::CommsOutcome;

pub struct ShipChannelManager<T: Map + Clone + PartialEq + Eq> {
    /// A channel that allows the Admiralty to communicate with the Cartographer.
    admiralty_channel: ShipToAdmiraltyChannel<T>,

    /// Maximum time (_milliseconds_) allowed for a ship to respond to a message from the Admiralty.
    response_deadline: u64,

    /// Maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    channel_capacity: usize,
}

impl<T: Map + Clone + PartialEq + Eq> ShipChannelManager<T> {
    pub fn admiralty_channel(&self) -> &ShipToAdmiraltyChannel<T> {
        &self.admiralty_channel
    }

    pub fn new(response_deadline: u64, channel_capacity: usize, admiralty_channel: ShipToAdmiraltyChannel<T>) -> Self {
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

/// Trait that defines helper functions for entities that have to manage messages from/to the Ships.
#[allow(unused)]
pub trait ShipMessageManager<T: Map + Clone + PartialEq + Eq> {
    /// Wait welcome message received by Admiralty
    // fn wait_welcome(&self) -> Welcome;

    /// Sends a message to the Admiralty.
    ///
    /// Intended to be used for select the action the ship want to do
    fn send_to_admiralty(&self, message: ShipToAdmiralty) -> CommsOutcome<ShipToAdmiralty>;

    /// Wait RoundOpen message received by Admiralty
    ///
    /// The ship then can select the action and call submit
    // fn round_open(&self) -> RoundOpen;

    ///
    fn receive_from_admiralty(&self) -> CommsOutcome<AdmiraltyToShip<T>>;
}
