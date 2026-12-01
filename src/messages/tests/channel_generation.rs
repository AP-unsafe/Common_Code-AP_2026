use ap_2026_common_code_messages::harness_prelude::*;
use geometry::{Cell, DefaultMap};
use shared::ShipId;

#[test]
fn channel_generation() {
    let ship_ids = ShipId::ALL;
    let mut chn_generator = ChannelGenerator::<DefaultMap>::generate_channels(ship_ids.into_iter(), 10);

    #[allow(unused_variables)]
    let adm = AdmiraltyChannelManager::new(100, 10, &mut chn_generator);
    for i in 0..6 {
        #[allow(unused_variables)]
        let shp = ShipChannelManager::new(100, 10, &mut chn_generator, ShipId { 0: i });
    }
    #[allow(unused_variables)]
    let crt = CartographerChannelManager::new(100, 10, &mut chn_generator);
}

#[test]
#[should_panic]
fn avoid_channel_duplication_ship() {
    let ship_ids = ShipId::ALL;
    let mut chn_generator = ChannelGenerator::<DefaultMap>::generate_channels(ship_ids.into_iter(), 10);

    #[allow(unused_variables)]
    let shp0 = ShipChannelManager::new(100, 10, &mut chn_generator, ShipId { 0: 0 });
    #[allow(unused_variables)]
    let shp1 = ShipChannelManager::new(100, 10, &mut chn_generator, ShipId { 0: 0 });
}

#[test]
#[should_panic]
fn avoid_channel_duplication_cartographer() {
    let ship_ids = ShipId::ALL;
    let mut chn_generator = ChannelGenerator::<DefaultMap>::generate_channels(ship_ids.into_iter(), 10);

    #[allow(unused_variables)]
    let crt0 = CartographerChannelManager::new(100, 10, &mut chn_generator);
    #[allow(unused_variables)]
    let crt1 = CartographerChannelManager::new(100, 10, &mut chn_generator);
}

#[test]
fn channel_function() {
    let ship_ids = ShipId::ALL;
    let mut chn_generator = ChannelGenerator::<DefaultMap>::generate_channels(ship_ids.into_iter(), 10);

    let adm = chn_generator.get_admiralty_endpoints();
    let shp = chn_generator.get_ship_endpoint(ShipId { 0: 0 });

    match adm
        .ships
        .get(&ShipId { 0: 0 })
        .unwrap()
        .tx
        .send(AdmiraltyToShip::GameOver {
            round: 1,
            reason: EndReason::Declared,
            outcome: Some(Outcome::Declared {
                winner: ShipId { 0: 0 },
                treasure: Cell { q: 1, r: 1 },
            }),
        }) {
        Ok(_) => {}
        Err(e) => panic!("Error sending message to ship: {:?}", e),
    }

    let res = shp.rx.try_recv().unwrap();

    println!("Received message from Admiralty: {:?}", res);

    assert_eq!(
        res,
        AdmiraltyToShip::GameOver {
            round: 1,
            reason: EndReason::Declared,
            outcome: Some(Outcome::Declared {
                winner: ShipId { 0: 0 },
                treasure: Cell { q: 1, r: 1 },
            }),
        }
    );
}
