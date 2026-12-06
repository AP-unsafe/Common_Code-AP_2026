use std::collections::BTreeSet;

use shared::ShipId;

use crate::harness_prelude::Event;

pub struct Report {
    pub to: BTreeSet<ShipId>,
    pub event: Event,
}
