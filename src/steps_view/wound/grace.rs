//! **When** an unanswered step may be called a wound — the two readings that
//! excuse the newest one (bl-776a): a driver at work on it, or a call too young
//! for a contradicting reading to have arrived. Split from the derivation along
//! that seam (bl-6816): the parent says *what* a step's wound is from its own
//! bytes, this says whether the world has had time to believe it.

use std::path::Path;

use super::Wound;
use crate::git_tree::AgentState;

/// Is a driver at work on this agent (§3.5)? Then its newest step is allowed
/// to be unanswered — a model call in flight, not a wound.
pub(in crate::steps_view) fn driven(state: AgentState) -> bool {
    matches!(state, AgentState::Live | AgentState::InFlight)
}

/// The **second** reason the newest step's unanswered shape may still be a call
/// in flight (§7.2, bl-90bf/bl-18e8; judged here since bl-776a): the liveness
/// half of [`driven`] is younger than its own catch-up latency.
///
/// The no-response wound's two halves do not share a clock. Its disk half is
/// read fresh at every ask; its liveness half rides the last published
/// snapshot, and a driver *taking* its flock emits no fs event — so for the
/// whole of [`Cadence::wound_grace`](crate::app::Cadence::wound_grace) after a
/// call starts, a genuinely-in-flight empty step reads as a wound. A structural
/// TOCTOU, not a bad classifier, and the fix is time: **a wound is stated only
/// once the reading that would contradict it has had time to arrive.** The wait
/// was a render-layer gate with no consumer in this crate and no carrier to a
/// seat, so every seat either hard-coded a window or flashed the alarm the
/// grace exists to prevent; spent here, the wound crosses **already-judged**
/// and a seat holds no period at all.
///
/// The anchor is the step's own `request.json` mtime — litany writes it
/// immediately before invoking the model, so it is that call's start (§5.1 #28,
/// the stamp `call_start_unix` already reads) and a fact about the world rather
/// than about any observer's first sight. No stamp means nothing on disk says
/// the step is young, and the wound stands.
///
/// **Only the unanswered classes** ([`Wound::Mute`]/[`Wound::Spoke`]) wait:
/// they are the two whose truth depends on the stale half. A refusal and an
/// output limit are settled on disk the instant they are written. Whole
/// seconds, rounding **down**: the grace bounds how long a healthy call may
/// look wounded, never how long a real wound is held back. A **zero** grace is
/// therefore no window at all rather than a special case, and a stamp *ahead*
/// of the caller's clock reads as an age of zero rather than a negative one —
/// §7.2's own convention for a derivation stamped after the reader (a clock
/// wound back, two boxes a second apart), and the conservative arm either
/// way.
pub(in crate::steps_view) fn in_flight_window(
    step: &Path,
    wound: &Wound,
    now_unix: i64,
    grace: std::time::Duration,
) -> bool {
    matches!(wound, Wound::Mute | Wound::Spoke(_)) && young(step, now_unix, grace)
}

/// The window on its own, without the wound-class guard above it — the §4.4
/// framing waits on the same reading for its own reason (bl-ab53). `Killed` is
/// what a tail with no terminal segment says, and a call in flight has exactly
/// that tail (§2.9), so the framing's in-flight arm rides the same stale-half
/// TOCTOU the wound does and is excused by the same seconds.
///
/// One clock, one anchor, one home: two spellings of "has this step had time to
/// be believed" would be two windows to re-tune.
pub(in crate::steps_view) fn young(step: &Path, now_unix: i64, grace: std::time::Duration) -> bool {
    let grace_secs = i64::try_from(grace.as_secs()).unwrap_or(i64::MAX);
    crate::git_tree::mtime_unix(&step.join(crate::steps_view::REQUEST_FILE))
        .is_some_and(|started| now_unix.saturating_sub(started).max(0) < grace_secs)
}
