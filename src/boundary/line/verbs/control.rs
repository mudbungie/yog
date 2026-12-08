//! The **capability family's** line grammar (VISION §4.11, §8.6): the floor's
//! two verbs, split out of [`super`] at §12's per-file budget,
//! beside the codec's own half of the same family.

use super::super::{Context, args};
use super::act;
use crate::boundary::{Action, Gesture};

/// `/revoke` and `/restore` — VISION §4.9's fifth rung over the §4.11 fold.
/// Neither names anything but itself: the conversation is the seat's own, as
/// `/flag`'s is, and the direction is the verb rather than a
/// word after it, because raising and lowering are two instructions and a
/// gesture is never read out of an absence.
pub(in crate::boundary::line) fn floor(
    verb: &str,
    tail: &str,
    ctx: &Context,
) -> Result<Gesture, String> {
    args::none(tail, verb)?;
    Ok(act(Action::Floor {
        workspace: args::workspace(ctx, verb)?,
        agent: args::agent(ctx, verb)?,
        raised: verb == "revoke",
    }))
}
