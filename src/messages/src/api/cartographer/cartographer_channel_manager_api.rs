use crate::channels::CartographerToAdmiraltyChannel;

use super::super::shared_channel_manager::ChannelManager;

use super::CartographerChannelManager;

impl CartographerChannelManager {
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
