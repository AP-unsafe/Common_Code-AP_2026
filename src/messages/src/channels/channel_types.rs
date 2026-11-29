use crossbeam_channel::{Receiver, Sender};
use geometry::Map;
use std::collections::BTreeMap;

use shared::ShipId;

use crate::messages::message_types::{
    AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty,
};

/// Communication endpoints owned by a Ship.
///
/// The Ship can submit actions and receive game updates.
pub struct ShipToAdmiraltyChannel<T: Map + Clone + PartialEq + Eq> {
    /// Sends submissions to the Admiralty.
    pub tx: Sender<ShipToAdmiralty>,

    /// Receives messages from the Admiralty.
    pub rx: Receiver<AdmiraltyToShip<T>>,
}

impl<T: Map + Clone + PartialEq + Eq> ShipToAdmiraltyChannel<T> {
    pub fn new(tx: Sender<ShipToAdmiralty>, rx: Receiver<AdmiraltyToShip<T>>) -> Self {
        Self { tx, rx }
    }
}

/// Communication endpoints owned by the Admiralty
/// for one specific Ship.
pub struct AdmiraltyToShipChannel<T: Map + Clone + PartialEq + Eq> {
    /// Sends game updates to the Ship.
    pub tx: Sender<AdmiraltyToShip<T>>,

    /// Receives submissions from the Ship.
    pub rx: Receiver<ShipToAdmiralty>,
}

impl<T: Map + Clone + PartialEq + Eq> AdmiraltyToShipChannel<T> {
    pub fn new(tx: Sender<AdmiraltyToShip<T>>, rx: Receiver<ShipToAdmiralty>) -> Self {
        Self { tx, rx }
    }
}

/// Communication endpoints owned by the Cartographer.
pub struct CartographerToAdmiraltyChannel {
    /// Sends control commands to the Admiralty.
    pub tx: Sender<CartographerToAdmiralty>,

    /// Receives complete game snapshots.
    pub rx: Receiver<AdmiraltyToCartographer>,
}

impl CartographerToAdmiraltyChannel {
    pub fn new(tx: Sender<CartographerToAdmiralty>, rx: Receiver<AdmiraltyToCartographer>) -> Self {
        Self { tx, rx }
    }
}

/// Communication endpoints owned by the Admiralty
/// for the Cartographer.
pub struct AdmiraltyToCartographerChannel {
    /// Sends complete game snapshots.
    pub tx: Sender<AdmiraltyToCartographer>,

    /// Receives control commands.
    pub rx: Receiver<CartographerToAdmiralty>,
}

impl AdmiraltyToCartographerChannel {
    pub fn new(tx: Sender<AdmiraltyToCartographer>, rx: Receiver<CartographerToAdmiralty>) -> Self {
        Self { tx, rx }
    }
}

/// Endpoints generated for the other components.
///
/// The harness distributes each endpoint to its owner.
pub struct GeneratedChannels<T: Map + Clone + PartialEq + Eq> {
    /// Communication endpoints for each Ship.
    pub ships: BTreeMap<ShipId, ShipToAdmiraltyChannel<T>>,

    /// Communication endpoints for the Cartographer.
    pub cartographer: CartographerToAdmiraltyChannel,
}

impl<T: Map + Clone + PartialEq + Eq> GeneratedChannels<T> {
    pub fn new(
        ships: BTreeMap<ShipId, ShipToAdmiraltyChannel<T>>,
        cartographer: CartographerToAdmiraltyChannel,
    ) -> Self {
        Self { ships, cartographer }
    }
}
