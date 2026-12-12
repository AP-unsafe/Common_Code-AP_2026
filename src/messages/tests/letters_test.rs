use ap_2026_common_code_messages::harness_prelude::*;
use clues::Clue;
use geometry::Cell;
use shared::{ShipId, TurnToken};
use views::MailRefused;

fn submission(outbox: Vec<Letter>) -> ShipToAdmiralty {
    ShipToAdmiralty::Submit {
        round: 1,
        token: TurnToken::new(1),
        action: Action::Hold,
        outbox,
    }
}

fn letter(clues: usize, text: &str) -> Letter {
    Letter {
        to: ShipId(1),
        clues: vec![
            Clue::Within {
                centre: Cell { q: 0, r: 0 },
                radius: 1,
            };
            clues
        ],
        text: text.to_string(),
    }
}

#[test]
fn accepts_every_limit_at_its_value() {
    assert_eq!(submission(vec![letter(4, &"a".repeat(256)); 3]).check_letters(), Ok(()));
}

#[test]
fn refuses_a_fourth_letter() {
    assert_eq!(
        submission(vec![letter(0, ""); 4]).check_letters(),
        Err(MailRefused::TooMuchMessages)
    );
}

#[test]
fn refuses_a_fifth_clue() {
    assert_eq!(
        submission(vec![letter(5, "")]).check_letters(),
        Err(MailRefused::TooMuchClues)
    );
}

#[test]
fn reports_clues_before_characters() {
    assert_eq!(
        submission(vec![letter(5, &"a".repeat(257))]).check_letters(),
        Err(MailRefused::TooMuchClues)
    );
}

#[test]
fn refuses_the_257th_character() {
    assert_eq!(
        submission(vec![letter(0, &"a".repeat(257))]).check_letters(),
        Err(MailRefused::TooMuchCharacters)
    );
}

#[test]
fn counts_characters_and_not_bytes() {
    assert_eq!(submission(vec![letter(0, &"è".repeat(256))]).check_letters(), Ok(()));
}
