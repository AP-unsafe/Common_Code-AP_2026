use ap_2026_common_code_messages::harness_prelude::*;
use geometry::{Cell, Map, Terrain};
use logging::{Fields, Loggable};
use shared::{IslandId, Params, ShipId, TurnMode, TurnToken};
use views::Rejection;

mod common;
use common::{new_shipview, new_spectatorview};

/// A map without `Debug`, to prove that `AdmiraltyToShip` does not require `T: Debug`.
#[derive(Clone, PartialEq)]
struct LocalMap;

impl Map for LocalMap {
    fn radius(&self) -> u32 {
        1
    }

    fn terrain(&self, _cell: Cell) -> Option<Terrain> {
        None
    }
}

fn submission(action: Action, outbox: Vec<Letter>) -> ShipToAdmiralty {
    ShipToAdmiralty::Submit {
        round: 1,
        token: TurnToken::new(1),
        action,
        outbox,
    }
}

fn letter(text: &str) -> Letter {
    Letter {
        to: ShipId(2),
        clues: vec![],
        text: text.into(),
    }
}

fn welcome() -> AdmiraltyToShip<LocalMap> {
    AdmiraltyToShip::Welcome {
        ship: ShipId(1),
        roster: vec![ShipId(0), ShipId(1)],
        params: Params::default(),
        map: LocalMap,
        weather_seed: 987_654_321,
    }
}

fn round_open() -> AdmiraltyToShip<LocalMap> {
    AdmiraltyToShip::RoundOpen {
        round: 1,
        deadline_ms: 1000,
        view: new_shipview(),
        token: TurnToken::new(1),
    }
}

fn round_result(inbox: Vec<Delivered>, rejected: Option<Rejection>) -> AdmiraltyToShip<LocalMap> {
    AdmiraltyToShip::RoundResult {
        round: 1,
        events: vec![],
        inbox,
        rejected,
    }
}

fn game_over(reason: EndReason) -> AdmiraltyToShip<LocalMap> {
    AdmiraltyToShip::GameOver {
        round: 1,
        reason,
        outcome: None,
    }
}

fn state_report(mode: TurnMode, letters: Vec<Relayed>) -> AdmiraltyToCartographer {
    AdmiraltyToCartographer::State {
        round: 1,
        state: new_spectatorview(),
        events: vec![],
        mode,
        letters,
    }
}

#[test]
fn set_mode_debug_hides_the_mode() {
    for mode in [TurnMode::Sequential, TurnMode::Simultaneous] {
        let debug = format!("{:?}", CartographerToAdmiralty::SetMode { mode });
        assert!(!debug.contains("Sequential"), "{debug}");
        assert!(!debug.contains("Simultaneous"), "{debug}");
    }
}

#[test]
fn state_debug_hides_the_mode() {
    for mode in [TurnMode::Sequential, TurnMode::Simultaneous] {
        let debug = format!("{:?}", state_report(mode, vec![]));
        assert!(!debug.contains("Sequential"), "{debug}");
        assert!(!debug.contains("Simultaneous"), "{debug}");
    }
}

#[test]
fn welcome_debug_hides_the_seed_and_the_map_without_a_debug_bound() {
    let debug = format!("{:?}", welcome());
    assert!(debug.contains("Welcome"), "{debug}");
    assert!(!debug.contains("987654321"), "{debug}");
    assert!(!debug.contains("LocalMap"), "{debug}");
}

#[test]
fn submit_debug_shows_the_letter_count_and_not_the_text() {
    let message = submission(Action::Hold, vec![letter("secret text"), letter("secret text")]);
    let debug = format!("{message:?}");
    assert!(debug.contains("outbox: 2"), "{debug}");
    assert!(!debug.contains("secret text"), "{debug}");
}

#[test]
fn round_result_debug_shows_the_letter_count_and_not_the_text() {
    let inbox = vec![
        Delivered {
            round: 1,
            from: ShipId(1),
            clues: vec![],
            text: "secret text".into(),
        },
        Delivered {
            round: 1,
            from: ShipId(3),
            clues: vec![],
            text: "secret text".into(),
        },
    ];
    let debug = format!("{:?}", round_result(inbox, None));
    assert!(debug.contains("inbox: 2"), "{debug}");
    assert!(!debug.contains("secret text"), "{debug}");
}

#[test]
fn state_debug_shows_the_letter_count_and_not_the_text() {
    let letters = vec![
        Relayed {
            round: 1,
            from: ShipId(1),
            to: ShipId(2),
            clues: vec![],
            text: "secret text".into(),
        },
        Relayed {
            round: 1,
            from: ShipId(2),
            to: ShipId(1),
            clues: vec![],
            text: "secret text".into(),
        },
    ];
    let debug = format!("{:?}", state_report(TurnMode::Sequential, letters));
    assert!(debug.contains("letters: 2"), "{debug}");
    assert!(!debug.contains("secret text"), "{debug}");
}

#[test]
fn kind_is_the_variant_name() {
    assert_eq!(submission(Action::Hold, vec![]).kind(), "Submit");
    assert_eq!(welcome().kind(), "Welcome");
    assert_eq!(round_open().kind(), "RoundOpen");
    assert_eq!(round_result(vec![], None).kind(), "RoundResult");
    assert_eq!(game_over(EndReason::Sunk).kind(), "GameOver");
    assert_eq!(CartographerToAdmiralty::Pause.kind(), "Pause");
    assert_eq!(CartographerToAdmiralty::Resume.kind(), "Resume");
    assert_eq!(CartographerToAdmiralty::Step.kind(), "Step");
    assert_eq!(
        CartographerToAdmiralty::SetMode {
            mode: TurnMode::Sequential
        }
        .kind(),
        "SetMode"
    );
    assert_eq!(
        CartographerToAdmiralty::SetDeadline { deadline_ms: 500 }.kind(),
        "SetDeadline"
    );
    assert_eq!(
        CartographerToAdmiralty::ExpireTurn { ship: ShipId(1) }.kind(),
        "ExpireTurn"
    );
    assert_eq!(CartographerToAdmiralty::Dump.kind(), "Dump");
    assert_eq!(state_report(TurnMode::Sequential, vec![]).kind(), "State");
}

#[test]
fn submit_fields_follow_the_action() {
    let cases = [
        (
            Action::Move {
                to: Cell { q: 1, r: -1 },
            },
            Fields {
                action: Some("Move"),
                cell: Some((1, -1)),
                ..Fields::default()
            },
        ),
        (
            Action::Moor { island: IslandId(3) },
            Fields {
                action: Some("Moor"),
                island: Some(3),
                ..Fields::default()
            },
        ),
        (
            Action::AskClue,
            Fields {
                action: Some("AskClue"),
                ..Fields::default()
            },
        ),
        (
            Action::Bombard { target: ShipId(4) },
            Fields {
                action: Some("Bombard"),
                other_ship: Some(4),
                ..Fields::default()
            },
        ),
        (
            Action::ProposeAlliance { to: ShipId(2) },
            Fields {
                action: Some("ProposeAlliance"),
                other_ship: Some(2),
                ..Fields::default()
            },
        ),
        (
            Action::AcceptAlliance { proposer: ShipId(5) },
            Fields {
                action: Some("AcceptAlliance"),
                other_ship: Some(5),
                ..Fields::default()
            },
        ),
        (
            Action::BreakAlliance,
            Fields {
                action: Some("BreakAlliance"),
                ..Fields::default()
            },
        ),
        (
            Action::Declare,
            Fields {
                action: Some("Declare"),
                ..Fields::default()
            },
        ),
        (
            Action::Hold,
            Fields {
                action: Some("Hold"),
                ..Fields::default()
            },
        ),
    ];
    for (action, expected) in cases {
        assert_eq!(submission(action, vec![]).fields(), expected, "{action:?}");
    }
}

#[test]
fn round_result_fields_name_the_rejection() {
    let already_allied = Rejection::AlreadyAllied { with: ShipId(3) };
    assert_eq!(
        round_result(vec![], Some(already_allied)).fields(),
        Fields {
            rejection: Some("AlreadyAllied"),
            ..Fields::default()
        }
    );
    assert_eq!(
        round_result(vec![], Some(Rejection::NotMoored)).fields(),
        Fields {
            rejection: Some("NotMoored"),
            ..Fields::default()
        }
    );
    assert_eq!(round_result(vec![], None).fields(), Fields::default());
}

#[test]
fn game_over_fields_name_the_reason() {
    let cases = [
        (EndReason::Sunk, "Sunk"),
        (EndReason::Declared, "Declared"),
        (EndReason::RoundCap, "RoundCap"),
    ];
    for (reason, name) in cases {
        assert_eq!(
            game_over(reason).fields(),
            Fields {
                reason: Some(name),
                ..Fields::default()
            }
        );
    }
}

#[test]
fn other_messages_have_no_fields() {
    assert_eq!(welcome().fields(), Fields::default());
    assert_eq!(round_open().fields(), Fields::default());
    assert_eq!(CartographerToAdmiralty::Pause.fields(), Fields::default());
    assert_eq!(CartographerToAdmiralty::Resume.fields(), Fields::default());
    assert_eq!(CartographerToAdmiralty::Step.fields(), Fields::default());
    assert_eq!(
        CartographerToAdmiralty::SetMode {
            mode: TurnMode::Simultaneous
        }
        .fields(),
        Fields::default()
    );
    assert_eq!(
        CartographerToAdmiralty::SetDeadline { deadline_ms: 500 }.fields(),
        Fields::default()
    );
    assert_eq!(
        CartographerToAdmiralty::ExpireTurn { ship: ShipId(1) }.fields(),
        Fields::default()
    );
    assert_eq!(CartographerToAdmiralty::Dump.fields(), Fields::default());
    assert_eq!(state_report(TurnMode::Sequential, vec![]).fields(), Fields::default());
}
