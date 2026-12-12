/// # Ship end reason
///
/// Describes why a Ship's participation in the game ended.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum EndReason {
    /// The Ship sank.
    Sunk,
    /// The Ship correctly declared the Treasure's location.
    Declared,
    /// The configured round limit was reached.
    RoundCap,
}

impl EndReason {
    /// Returns the name of the variant, such as `Sunk`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            EndReason::Sunk => "Sunk",
            EndReason::Declared => "Declared",
            EndReason::RoundCap => "RoundCap",
        }
    }
}
