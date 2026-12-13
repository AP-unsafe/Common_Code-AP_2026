# Result

## Changes
- `ShipRound` holds a `Span`: it is `Send` and `Sync`, so a ship can keep it as
  a field. `ShipRound::new` creates the round, `ShipRound::enter` enters it.
- Ship rounds have no parent, so they never nest.
- Round spans write the number as `round`, like events, instead of `n`.
- `GameScope::round` is `#[must_use]`.
- Updated the tests and added three; updated the crate documentation.

These changes resolve issue #97.

## Validation
- fmt, clippy pedantic, crate tests and workspace check: passed.
- New tests: `ShipRound` is `Send`, rounds do not nest, one name for the round.

## Questions and answers
- **Why could a ship with a `ShipRound` field not move to its thread?**
  `ShipRound` held an `EnteredSpan`, which is not `Send`: `tracing` tracks the
  entered spans separately for each thread.
- **Was building the ship inside its thread not enough?** It compiles, but no
  rule makes every harness do it, and each group writes its own.
- **Why did ship rounds nest?** `self.round = ShipRound::enter(..)` created the
  new round while the old one was still entered.
- **Can a ship avoid calling `enter()`?** Not if it keeps the round as a field.
  One call where a message is handled is enough; without it, events have no
  round number.
- **Why not `unsafe impl Send`?** The crate denies `unsafe`, and a moved guard
  attaches a ship's round to the events of the wrong thread.
- **Does `ShipTrait` need a `Send` bound?** No. It is the `shiptrait` group's
  choice and this fix does not depend on it.
- **Does another group have to change its code?** Only ships that already call
  `ShipRound::enter(ship, n)`: they call `new`, then `enter`.