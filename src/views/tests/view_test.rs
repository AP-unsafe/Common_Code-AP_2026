//! Integration tests for [`ShipStatus`] and [`ShipView`].
//!
//! Verifies field-by-field structural equality, cloning, and `Debug` formatting
//! using only the public types provided by the workspace.

use std::collections::BTreeSet;

use ap_2026_common_code_views::{ShipStatus, ShipView};
use geometry::Cell;
use shared::ShipId;

#[test]
fn ship_status_afloat_compares_every_field() {
    // `Cell` uses axial coordinates `(q, r)` with public `i32` fields.
    let base = ShipStatus::Afloat {
        position: Cell { q: 2, r: -1 },
        hull: 100,
        moored: false,
        ally: Some(ShipId(1)),
        owned_clues: BTreeSet::new(),
    };

    // Identical clone must compare equal.
    assert_eq!(base, base.clone());
    assert!(!format!("{base:?}").is_empty());

    // Changing any single field (`position`, `hull`, `moored`, `ally`) must break equality.
    let diff_position = ShipStatus::Afloat {
        position: Cell { q: 2, r: 0 },
        hull: 100,
        moored: false,
        ally: Some(ShipId(1)),
        owned_clues: BTreeSet::new(),
    };
    let diff_hull = ShipStatus::Afloat {
        position: Cell { q: 2, r: -1 },
        hull: 75,
        moored: false,
        ally: Some(ShipId(1)),
        owned_clues: BTreeSet::new(),
    };
    let diff_moored = ShipStatus::Afloat {
        position: Cell { q: 2, r: -1 },
        hull: 100,
        moored: true,
        ally: Some(ShipId(1)),
        owned_clues: BTreeSet::new(),
    };
    let diff_ally = ShipStatus::Afloat {
        position: Cell { q: 2, r: -1 },
        hull: 100,
        moored: false,
        ally: None,
        owned_clues: BTreeSet::new(),
    };

    assert_ne!(base, diff_position);
    assert_ne!(base, diff_hull);
    assert_ne!(base, diff_moored);
    assert_ne!(base, diff_ally);
}

#[test]
fn ship_status_sunk_compares_round_and_clues_and_differs_from_afloat() {
    // `shared::Round` is a type alias for `u32`.
    let sunk = ShipStatus::Sunk {
        sunk_round: 5,
        full_strength_clues_at_sinking: 2,
    };
    let diff_round = ShipStatus::Sunk {
        sunk_round: 6,
        full_strength_clues_at_sinking: 2,
    };
    let diff_clues = ShipStatus::Sunk {
        sunk_round: 5,
        full_strength_clues_at_sinking: 3,
    };
    let afloat = ShipStatus::Afloat {
        position: Cell { q: 0, r: 0 },
        hull: 100,
        moored: false,
        ally: None,
        owned_clues: BTreeSet::new(),
    };

    assert_eq!(sunk, sunk.clone());
    assert_ne!(sunk, diff_round);
    assert_ne!(sunk, diff_clues);
    assert_ne!(sunk, afloat);
    assert!(!format!("{sunk:?}").is_empty());
}

#[test]
fn ship_view_compares_visible_entries_and_status() {
    let status = ShipStatus::Afloat {
        position: Cell { q: 0, r: 0 },
        hull: 50,
        moored: false,
        ally: None,
        owned_clues: BTreeSet::new(),
    };

    let view_a = ShipView {
        view: vec![
            (ShipId(1), Cell { q: 1, r: 0 }),
            (ShipId(2), Cell { q: 0, r: 1 }),
        ],
        ship_status: status.clone(),
    };

    // Because `view` is a `Vec`, element order is part of structural equality.
    let view_reordered = ShipView {
        view: vec![
            (ShipId(2), Cell { q: 0, r: 1 }),
            (ShipId(1), Cell { q: 1, r: 0 }),
        ],
        ship_status: status,
    };

    let view_sunk = ShipView {
        view: vec![],
        ship_status: ShipStatus::Sunk {
            sunk_round: 4,
            full_strength_clues_at_sinking: 0,
        },
    };

    assert_eq!(view_a, view_a.clone());
    assert_ne!(view_a, view_reordered);
    assert_ne!(view_a, view_sunk);
    assert!(!format!("{view_a:?}").is_empty());
}
