use geometry::Map;
use shared::ShipId;

use crate::{api::ship::ShipChannelManager, channels::channel_generation::*};

pub use crate::channels::channel_management::ChannelManager;

impl<T: Map + Clone + PartialEq + Eq> ShipChannelManager<T> {
    pub fn new(
        response_deadline: u64,
        channel_capacity: usize,
        channel_generator: &mut ChannelGenerator<T>,
        shipid: ShipId,
    ) -> Self {
        Self {
            admiralty_channel: channel_generator.get_ship_endpoint(shipid),
            response_deadline,
            channel_capacity,
        }
    }
}

impl<T: Map + Clone + PartialEq<Self> + Eq> ChannelManager for ShipChannelManager<T> {
    fn get_response_deadline(&self) -> u64 {
        self.response_deadline
    }

    fn get_channel_capacity(&self) -> usize {
        self.channel_capacity
    }

    fn set_response_deadline(&mut self, response_deadline: u64) {
        self.response_deadline = response_deadline;
    }

    fn set_channel_capacity(&mut self, channel_capacity: usize) {
        self.channel_capacity = channel_capacity;
    }
}
