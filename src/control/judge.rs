//! The **judgment vocabulary** (VISION §4.11 items 4, 6, 7; DESIGN §8.6): a
//! ruling, the shipped default table, and the per-conversation floor read back
//! off the trail ([`floor`]).
//!
//! **Two rulings, and no third** (bl-42c7). A call passes or it is refused in
//! band; nothing parks for the operator. A model that needs a decision asks
//! for it in prose and the operator replies in the conversation, so the
//! control holds no question open and there is no answer to fold.
//!
//! The control writes nothing, ever. Everything it needs has a home somewhere
//! else already:
//!
//! - **standing policy** is the shipped [`Table`], overridden row by row by the
//!   workspace's own [`Policy`](super::policy::Policy) when it declares one —
//!   absence *is* the defaults, the `cadence.yaml` severability pattern;
//! - **floors** are `ops.jsonl` rows, which are at once the audit and the
//!   fold's memory. No new durable artifact; I2 holds at three.

/// The trail fold: the per-conversation floors, read back off `ops.jsonl`.
pub mod floor;
/// The shipped default table — the ruling for a class nobody has overridden.
pub mod table;
pub use floor::Floors;
pub use table::Table;

/// What the policy says about a class, before a reason is attached.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Ruling {
    Pass,
    Refuse,
}

impl Ruling {
    /// The ruling as a `capability.yaml` table row spells it.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Ruling::Pass => "pass",
            Ruling::Refuse => "refuse",
        }
    }

    /// The ruling a row's word names, or `None` for anything else — `hold`
    /// included, which named a verdict this control no longer has: a row that
    /// spells it is not a row.
    pub fn of(word: &str) -> Option<Ruling> {
        [Ruling::Pass, Ruling::Refuse]
            .into_iter()
            .find(|r| r.word() == word)
    }
}

#[cfg(test)]
mod tests;
