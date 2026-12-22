//! **One conversation's own binding** (DESIGN §9.4; REMOTE §9.29, bl-2ee3):
//! the provider row, the model id and the two tuning knobs, said for the one
//! conversation in front of the operator rather than for a role every
//! conversation in the workspace runs.
//!
//! litany's **model mark** is the mechanism (its ARCH §4.3, upstream bl-246f):
//! `refs/litany/model/<agent>`, a blob carrying these four fields, overlaid on
//! the role's `roles:` entry at every step boundary. This is the value yog
//! hands that verb, and it is **whole** for litany's own reason — a mark is a
//! complete binding read without reference to what it replaced, so an absent
//! knob means *none requested* and never *keep the lineage's*. A gesture that
//! carried one field would make the server copy the other three out of the
//! workspace's role behind the operator's back; a seat that shows four values
//! sends the four it shows.
//!
//! The vocabulary is [`tuning`](super::tuning)'s: the closed [`Effort`] a
//! gesture asserts, and a checkbox for the priority lane.

use super::Effort;

/// The four fields a model mark carries, as one gesture states them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    /// The brazen provider row the conversation's model calls go through.
    pub provider: String,
    /// The model id on that row.
    pub model: String,
    /// The reasoning level requested, or `None` for the provider's default.
    pub effort: Option<Effort>,
    /// Whether the calls ask the provider's priority lane.
    pub priority: bool,
}

impl Binding {
    /// The tail of `litany model <ws> <agent> …` that writes this binding: the
    /// pair, then each knob only when it is set — the verb's own spelling of
    /// an absence is the flag left off.
    pub fn argv(&self) -> Vec<String> {
        let mut out = vec![self.provider.clone(), self.model.clone()];
        if let Some(level) = self.effort {
            out.extend(["--effort".to_owned(), level.as_str()]);
        }
        if self.priority {
            out.push("--priority".to_owned());
        }
        out
    }
}
