//! Integration tests for [`EntityId`] and [`ShipPosition`].
//!
//! Uses only the public items exported by `ap_2026_common_code_views` and `shared`,
//! without defining any custom structs or helper functions.

use ap_2026_common_code_views::{EntityId, ShipPosition, ShipView};
use geometry::Cell;
use shared::{IslandId, ShipId};

#[test]
fn ship_id_roundtrip_across_all_u8_indices() {
    // `EntityId` requires `from_index` and `index` to be exact inverses
    // across the entire `0..=255` range supported by `u8`.
    for i in 0..=usize::from(u8::MAX) {
        let id = ShipId::from_index(i);
        assert_eq!(id.index(), i);
    }
}

#[test]
fn island_id_roundtrip_across_all_u8_indices() {
    // Same round-trip contract verified for `IslandId`.
    for i in 0..=usize::from(u8::MAX) {
        let id = IslandId::from_index(i);
        assert_eq!(id.index(), i);
    }
}

#[test]
fn entity_id_truncates_indices_above_u8_max_without_panicking() {
    // Documented overflow behavior in `traits.rs`: `idx as u8` wraps modulo 256
    // rather than panicking when `idx > u8::MAX as usize`.
    assert_eq!(ShipId::from_index(256), ShipId(0));
    assert_eq!(ShipId::from_index(257), ShipId(1));
    assert_eq!(ShipId::from_index(511), ShipId(255));

    assert_eq!(IslandId::from_index(256), IslandId(0));
    assert_eq!(IslandId::from_index(258), IslandId(2));
    assert_eq!(IslandId::from_index(511), IslandId(255));
}

#[test]
fn entity_id_preserves_copy_and_equality_semantics() {
    // `EntityId: Copy` ensures IDs can be passed by value into `KeyedSource::get`
    // without moving ownership.
    let ship = ShipId::from_index(7);
    let ship_copy = ship;
    assert_eq!(ship.index(), ship_copy.index());

    let island = IslandId::from_index(3);
    let island_copy = island;
    assert_eq!(island.index(), island_copy.index());
}

#[test]
fn ship_position_type_alias_is_a_valid_fat_pointer_trait_object() {
    // `Box<ShipPosition<T>>` expands to `Box<dyn KeyedSource<Key = ShipId, Value = Option<T>>>`.
    // A boxed trait object is a fat pointer (data pointer + vtable pointer),
    // so its size must be twice the size of a regular `usize`.
    let fat_ptr_size = 2 * std::mem::size_of::<usize>();
    assert_eq!(std::mem::size_of::<Box<ShipPosition<Cell>>>(), fat_ptr_size);
    assert_eq!(std::mem::size_of::<Box<ShipPosition<ShipView>>>(), fat_ptr_size);

}
