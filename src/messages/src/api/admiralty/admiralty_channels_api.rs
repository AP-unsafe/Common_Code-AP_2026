//! This module contains helper functions to help manage messages and channels

use crossbeam_channel::{Receiver, Sender, bounded};
use geometry::Map;
use shared::ShipId;
use std::collections::BTreeMap;

use crate::api::admiralty::AdmiraltyChannelManager;
use crate::api::admiralty::admiralty_channels::ChannelsCreation;
use crate::channels::{
    AdmiraltyToCartographerChannel, AdmiraltyToShipChannel, CartographerToAdmiraltyChannel, ShipToAdmiraltyChannel,
};

use crate::messages::message_types::{
    AdmiraltyToCartographer, AdmiraltyToShip, CartographerToAdmiralty, ShipToAdmiralty,
};

use super::super::shared_channel_manager::ChannelManager;

// impl<T: Map + Clone + PartialEq + Eq> GeneratedChannels<T> {
//     pub fn new(
//         ships: HashMap<ShipId, ShipToAdmiraltyChannel<T>>,
//         cartographer: CartographerToAdmiraltyChannel,
//     ) -> Self {
//         Self { ships, cartographer }
//     }
// }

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
            cartographer_channel: admirality_to_cartographer_channel,
            response_deadline,
            channel_capacity,
        };

        let generated_channels = GeneratedChannels {
            ships: ship_to_admirality_channels,
            cartographer: cartographer_to_admirality_channel,
        };

        (channel_organizer, generated_channels)
    }

    /// Removes a ship from the BTreeMap of memorized (ShipId, AdmiraltyToShipChannel).
    pub fn remove_ship(&mut self, ship_id: ShipId) {
        self.ship_channels.remove(&ship_id);
    }
}

impl<T: Map + Clone + PartialEq + Eq> ChannelsCreation<T> for AdmiraltyChannelManager<T> {
    /// Generates the tuple (Sender, Receiver) for the channel : **Admiralty -> Ship**
    fn generate_channels_admiralty_to_ship(
        channel_capacity: usize,
    ) -> (Sender<AdmiraltyToShip<T>>, Receiver<AdmiraltyToShip<T>>) {
        bounded::<AdmiraltyToShip<T>>(channel_capacity)
    }

    /// Generates the tuple (Sender, Receiver) for the channel : **Ship -> Admiralty**
    fn generate_channels_ship_to_admiralty(
        channel_capacity: usize,
    ) -> (Sender<ShipToAdmiralty>, Receiver<ShipToAdmiralty>) {
        bounded::<ShipToAdmiralty>(channel_capacity)
    }

    /// Generates the tuple (Sender, Receiver) for the channel : **Admiralty -> Cartographer**
    fn generate_channels_admiralty_to_cartographer(
        channel_capacity: usize,
    ) -> (Sender<AdmiraltyToCartographer>, Receiver<AdmiraltyToCartographer>) {
        bounded::<AdmiraltyToCartographer>(channel_capacity)
    }

    /// Generates the tuple (Sender, Receiver) for the channel : **Cartographer -> Admiralty**
    fn generate_channels_cartographer_to_admiralty(
        channel_capacity: usize,
    ) -> (Sender<CartographerToAdmiralty>, Receiver<CartographerToAdmiralty>) {
        bounded::<CartographerToAdmiralty>(channel_capacity)
    }

    /// Generates the channels for each ship.
    ///
    /// # Returns
    /// Returns two BTreeMap in a tuple :
    /// 1. Contains the channels used by the Admiralty to talk to each ship.
    /// 2. Contains the channels used by each ship to talk to the Admiralty.
    fn generate_ship_channels<U: Iterator<Item = ShipId>>(
        ship_ids: U,
        channel_capacity: usize,
    ) -> (
        BTreeMap<ShipId, ShipToAdmiraltyChannel<T>>,
        BTreeMap<ShipId, AdmiraltyToShipChannel<T>>,
    ) {
        let mut ship_to_admiralty_channels = BTreeMap::new();
        let mut admirality_to_ship_channels = BTreeMap::new();

        for ship_id in ship_ids {
            let (to_ship_sender, to_ship_receiver) = Self::generate_channels_admiralty_to_ship(channel_capacity);
            let (from_ship_sender, from_ship_receiver) = Self::generate_channels_ship_to_admiralty(channel_capacity);

            ship_to_admiralty_channels.insert(ship_id, ShipToAdmiraltyChannel::new(from_ship_sender, to_ship_receiver));
            admirality_to_ship_channels
                .insert(ship_id, AdmiraltyToShipChannel::new(to_ship_sender, from_ship_receiver));
        }

        (ship_to_admiralty_channels, admirality_to_ship_channels)
    }

    /// Generates the channels for the cartographer.
    fn generate_cartographer_channels(
        channel_capacity: usize,
    ) -> (CartographerToAdmiraltyChannel, AdmiraltyToCartographerChannel) {
        let (to_cartographer_sender, to_cartographer_receiver) =
            Self::generate_channels_admiralty_to_cartographer(channel_capacity);
        let (from_cartographer_sender, from_cartographer_receiver) =
            Self::generate_channels_cartographer_to_admiralty(channel_capacity);

        (
            CartographerToAdmiraltyChannel::new(from_cartographer_sender, to_cartographer_receiver),
            AdmiraltyToCartographerChannel::new(to_cartographer_sender, from_cartographer_receiver),
        )
    }
}

impl<T: Map + Clone + PartialEq + Eq> ChannelManager for AdmiraltyChannelManager<T> {
    fn set_response_deadline(&mut self, response_deadline: u64) {
        self.response_deadline = response_deadline;
    }

    fn get_response_deadline(&self) -> u64 {
        self.response_deadline
    }

    fn set_channel_capacity(&mut self, channel_capacity: usize) {
        self.channel_capacity = channel_capacity;
    }

    fn get_channel_capacity(&self) -> usize {
        self.channel_capacity
    }
}
