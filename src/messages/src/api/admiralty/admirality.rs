use geometry::Map;
use shared::ShipId;

use crate::messages::message_types::{
    AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty,
};

pub use crate::channels::CommsOutcome;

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
