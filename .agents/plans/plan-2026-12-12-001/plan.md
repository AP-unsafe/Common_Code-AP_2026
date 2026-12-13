# Plan: fix `ShipRound` and improve round logging

1. `ShipRound` holds a `Span` instead of an `EnteredSpan`, so it is `Send` and a
   ship can keep it as a field.
2. `ShipRound::new` creates the span with `parent: None`, so rounds never nest;
   `ShipRound::enter` returns the guard.
3. Both round spans write the number as `round`, instead of `n`.
4. `GameScope::round` becomes `#[must_use]`, so a discarded round gives a warning.
5. Update the existing tests, add tests for the new behaviour and update the
   crate documentation.

These changes also resolve issue #97, "ShipRound prevents ShipAgent from
implementing Send".