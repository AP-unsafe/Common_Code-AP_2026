use crate::{channels::ShipToAdmiraltyChannel, messages::message_types};

pub struct ShipChannelManager {
    /// A channel that allows the Admiralty to communicate with the Cartographer.
    admiralty_channel: ShipToAdmiraltyChannel,

    /// Maximum time (_milliseconds_) allowed for a ship to respond to a message from the Admiralty.
    response_deadline: u64,

    /// Maximum capacity of the channels used for communication between the Admiralty and the Ships or the Cartographer.
    channel_capacity: usize,
}

/// Trait that defines helper functions for entities that have to manage messages from/to the Ships.
#[allow(unused)]
pub trait ShipMessageManager {
    /// Wait welcome message received by Admiralty
    // fn wait_welcome(&self) -> Welcome;

    /// Sends a message to the Admiralty.
    ///
    /// Intended to be used for select the action the ship want to do
    fn ship_to_admiralty_send(&self, message: ShipToAdmiralty) -> CommsOutcome<ShipToAdmiralty>;

    /// Wait RoundOpen message received by Admiralty
    ///
    /// The ship then can select the action and call submit
    // fn round_open(&self) -> RoundOpen;

    /// 
    fn admiralty_to_ship_receive(&self) -> CommsOutcome<AdmiraltyToShip>;
}
