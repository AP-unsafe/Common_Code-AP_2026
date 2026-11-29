use std::collections::HashMap;

use shared::ShipId;

use super::admiralty_channels_communication::CommsOutcome;

use crate::messages::{
    AdmiraltyToShip,
    ShipToAdmiralty,
    AdmiraltyToCartographer,
    CartographerToAdmiralty
};

use crate::channels::{
    AdmiraltyToShipChannel,
    ShipToAdmiraltyChannel,
    AdmiraltyToCartographerChannel,
    CartographerToAdmiraltyChannel
};

pub struct AdmiraltyChannelManager {
    /// A HashMap that maps a ShipId to its respective channels that allow the Admiralty to communicate with that Ship.
    ship_channels: HashMap<ShipId, AdmiraltyToShipChannel>,

    /// A channel that allows the Admiralty to communicate with the Cartographer.
    cartographer_channel: AdmiraltyToCartographerChannel,

    /// Maximum time (_milliseconds_) allowed for a ship to respond to a message from the Admiralty.
    response_deadline: u64,

    /// Maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    channel_capacity: usize,
}

/// functions for entities that have to manage messages from/to the Admiralty
#[allow(unused)]
pub trait AdmiraltyMessageManager {
    /// Sends a message to all ships.
    ///
    /// Intended to be used for system messages like Welcome and GameOver
    fn admiralty_to_ship_broadcast(&mut self, message: AdmiraltyToShip);
    /// Sends a message to a specific ship.
    fn admiralty_to_ship_send(&mut self, ship_id: ShipId, message: AdmiraltyToShip) -> CommsOutcome<AdmiraltyToShip>;
    /// Receives a message from a specific ship.
    fn ship_to_admiralty_receive(&mut self, ship_id: ShipId) -> CommsOutcome<ShipToAdmiralty>;

    /// Sends a message to the cartographer.
    fn admiralty_to_cartographer_send(&self, message: AdmiraltyToCartographer) -> CommsOutcome<AdmiraltyToCartographer>;
    /// Receives a message from the cartographer.
    fn cartographer_to_admiralty_receive(&self) -> CommsOutcome<CartographerToAdmiralty>;
}

