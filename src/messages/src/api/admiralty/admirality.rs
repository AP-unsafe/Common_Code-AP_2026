use std::collections::HashMap;

use geometry::Map;
use shared::ShipId;

use crate::{
    api::admiralty::admiralty_channels_communication::*,
    channels::{AdmiraltyToCartographerChannel, AdmiraltyToShipChannel},
    messages::message_types::{AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty},
};

pub use crate::channels::CommsOutcome;

/// Struct that manages the channels used by the Admiralty to communicate with the Ships and the Cartographer.
///
/// Stores :
/// - A HashMap that maps a ShipId to its respective channels that allow the Admiralty to communicate with that Ship.
/// - A channel that allows the Admiralty to communicate with the Cartographer.
/// - The maximum time (in milliseconds) allowed for a ship to respond to a message from the Admiralty.
/// - The maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
pub struct AdmiraltyChannelManager<T: Map + Clone + PartialEq + Eq> {
    /// A HashMap that maps a ShipId to its respective channels that allow the Admiralty to communicate with that Ship.
    ship_channels: HashMap<ShipId, AdmiraltyToShipChannel<T>>,

    /// A channel that allows the Admiralty to communicate with the Cartographer.
    cartographer_channels: AdmiraltyToCartographerChannel,

    /// Maximum time (_milliseconds_) allowed for a ship to respond to a message from the Admiralty.
    response_deadline: u64,

    /// Maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    channel_capacity: usize,
}

impl<T: Map + Clone + PartialEq + Eq> AdmiraltyChannelManager<T> {
    /// Creates a new instance of AdmiraltyChannelManager.
    pub fn new<U: Iterator<Item = ShipId>>(
        response_deadline: u64,
        channel_capacity: usize,
        ship_ids: U,
    ) -> (Self, GeneratedChannels<T>) {
        let (cartographer_to_admirality_channel, admirality_to_cartographer_channel) =
            AdmiraltyChannelManager::<T>::generate_cartographer_channels(channel_capacity);

        let (ship_to_admirality_channels, admirality_to_ship_channels) =
            Self::generate_ship_channels(ship_ids, channel_capacity);

        let channel_organizer = Self {
            ship_channels: admirality_to_ship_channels,
            cartographer_channels: admirality_to_cartographer_channel,
            response_deadline,
            channel_capacity,
        };

        let generated_channels = GeneratedChannels {
            ships: ship_to_admirality_channels,
            cartographer: cartographer_to_admirality_channel,
        };

        (channel_organizer, generated_channels)
    }

    /// Returns a mutable reference to the HashMap that maps a ShipId to its respective channels that allow the Admiralty to communicate with that Ship.
    pub fn ship_channels(&mut self) -> &mut HashMap<ShipId, AdmiraltyToShipChannel<T>> {
        &mut self.ship_channels
    }

    /// Returns a mutable reference to the channel that allows the Admiralty to communicate with the Cartographer.
    pub fn cartographer_channel(&mut self) -> &mut AdmiraltyToCartographerChannel {
        &mut self.cartographer_channels
    }

    /// Returns the maximum time (in milliseconds) allowed for a ship to respond to a message from the Admiralty.
    pub fn get_response_deadline(&self) -> u64 {
        self.response_deadline
    }

    /// Returns the maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    pub fn get_channel_capacity(&self) -> usize {
        self.channel_capacity
    }

    /// Sets the maximum time (in milliseconds) allowed for a ship to respond to a message from the Admiralty.
    pub fn set_response_deadline(&mut self, response_deadline: u64) {
        self.response_deadline = response_deadline;
    }

    /// Sets the maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    pub fn set_channel_capacity(&mut self, channel_capacity: usize) {
        self.channel_capacity = channel_capacity;
    }

    /// Removes a ship from the HashMap of memorized (ShipId, AdmiraltyToShipChannel).
    pub fn remove_ship(&mut self, ship_id: ShipId) {
        self.ship_channels.remove(&ship_id);
    }
}

/// Trait that the messaging system of the Admiralty has to implement in order to manage messages from/to the Ships and the Cartographer.
pub trait AdmiraltyMessageManager<T: Map + Clone + PartialEq + Eq> {
    /// Sends a message to all ships.
    ///
    /// Intended to be used for system messages like `Welcome` and `GameOver`
    fn broadcast_to_ship(&mut self, message: AdmiraltyToShip<T>);
    /// Sends a message to a specific ship.
    fn send_to_ship(&mut self, ship_id: ShipId, message: AdmiraltyToShip<T>) -> CommsOutcome<AdmiraltyToShip<T>>;
    /// Receives a message from a specific ship.
    fn receive_from_ship(&mut self, ship_id: ShipId) -> CommsOutcome<ShipToAdmiralty>;
    /// Sends a message to the cartographer.
    fn send_to_cartographer(&mut self, message: AdmiraltyToCartographer) -> CommsOutcome<AdmiraltyToCartographer>;
    /// Receives a message from the cartographer.
    fn receive_from_cartographer(&mut self) -> CommsOutcome<CartographerToAdmiralty>;
}
