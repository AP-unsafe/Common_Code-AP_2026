use geometry::Map;

use crate::api::ship::ChannelManager;
use crate::channels::channel_generation::*;

use super::CartographerChannelManager;

impl CartographerChannelManager {
    pub fn new<T: Map + Clone + PartialEq + Eq>(
        response_deadline: u64,
        channel_generator: &mut ChannelGenerator<T>,
    ) -> Self {
        Self {
            admiralty_channel: channel_generator.get_cartographer_endpoint(),
            response_deadline,
            channel_capacity: channel_generator.channel_capacity.clone(),
        }
    }
}

impl ChannelManager for CartographerChannelManager {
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
