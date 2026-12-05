//! The §7.3 **step wound**: what went wrong with one step, said in words where
//! the step is rendered. Three classes, which is the whole of the vocabulary:
//!
//! - **No response** — no answer came and the step never settled: the driver
//!   died before the model produced anything, or every attempt failed in band
//!   (bl-6816) — and since bl-55d8, why.
//! - **Output limit** — the model call framed cleanly and the *turn* did not
//!   end: the request's `max_tokens` ran out mid-utterance (§4.4
//!   [`Ending::OutputLimit`], bl-fb87). Framing alone paints that step `✔
//!   complete`, which is true of the transport and a lie about the turn — the
//!   same quiet-step misreading the no-response class exists to correct, one
//!   layer up.
//! - **Refused** — the provider said no: the step settled `Failed` with an
//!   auth-shaped error, which is §8.3's [`AuthFailure`] classification exactly.
//!   The arm **wraps that answer** rather than restating it, so the Login
//!   affordance and the wound are one fact with one derivation; what the arm
//!   adds is that the refusal is now IN the vocabulary, which is what makes
//!   [`latest_wound`] total over the ways a conversation dies quietly and lets
//!   the §8.5 transcript seat one notice for all of them (bl-015b).
//!
//! The no-response class, in detail:
//!
//! Without this state such a step reads as a quiet one — `Framing::Killed`
//! paints the same ash "stopped" badge a mid-stream kill gets, over a
//! `0 attempts · 0 tok` row that looks like nothing happened, while STORIES S0
//! step 4 promises "any step failure is a rendered fact" and §7.3 that a failed
//! action is never stderr-only.
//!
//! The **state** is two observations — the same pair §3.5 already composes for
//! agent state, nothing stored (§5.1 #13):
//!
//! - **Unanswered on disk** — the step's `meta.json` is absent *and* its
//!   `response.json` is either empty (absent or zero-length) or a `Failed`
//!   tail: every attempt ended on an in-band `error` (bl-6816). litany writes
//!   `meta.json` only after the model call returns (ARCH §2.3 — its dispatch
//!   loop short-circuits on the call's own error before `write_meta`), so
//!   either shape says exactly: no answer came and the step never settled.
//! - **Nobody driving** — a live driver's newest step is legitimately
//!   unanswered for the moments between opening `response.json` and the first
//!   streamed event, so the wound is claimed only of an agent whose lock is
//!   free (§3.5). Never a false definite (§10).
//!
//! Only the newest step can be the one a driver is filling, so the liveness
//! observation gates that step alone — an earlier unanswered step is
//! unambiguous, and stays rendered as the place the conversation died.
//!
//! The **reason** is [`crate::git_tree::failure`]'s answer for the step —
//! the one home for *why a model call failed*, which the agent row's
//! `failed: …` clause reads too (bl-6816). For a `Failed` tail it is the
//! in-band `error` event's message: brazen reached the provider, or tried to,
//! and said what happened (*"HTTP transport: … name resolution"*). Until
//! bl-6816 that shape derived no wound at all, so the transcript ended on the
//! last tool result while the roster row said why. For an empty response it is
//! the step's `stderr.log`, which is the whole of bl-55d8. litany ARCH §2.3
//! on `stderr.log`, verbatim: *"the adapter subprocess's stderr, appended
//! once per attempt across the model call.
//! **Empty on an ordinary run**: brazen speaks every failure in-band on stdout
//! (§4.4), so bytes here mean the adapter failed outside that contract — a
//! startup failure (a malformed brazen config, an unreadable credstore) that
//! produced no events at all."* That is this wound's class exactly, so the
//! file is not a hint about the cause — it **is** the cause, in the adapter's
//! own words, sitting in the step yog is already reading.
//!
//! **It is not a new state, and it is not a new stored fact** (bl-55d8,
//! bl-6816): the read is gated on the predicate (a healthy step pays
//! nothing), the words are re-read from disk every derivation like every
//! other §5.1 fact, and the failed tail is one more shape of the same state
//! on the wire — `no_response` with `wound_reason`, no new class token.
//!
//! **Where it is NOT.** Until bl-55d8 the banner pointed at the ops surface —
//! *"the driver's own stderr is in the activity trail below"*. For the class
//! the operator actually hit that pointer is empty: a turn continued by
//! `litany message` is driven by a child **litany** launched, not by a yog
//! detached spawn, so no §8.1 per-spawn sink exists to fold into a `-2` ops row
//! at all. The step's own `stderr.log` is the only copy, which is why the
//! sentence now carries the bytes instead of naming a place to look.
//!
//! Deliberately *not* a reproduction hatch (§8.4 `yog exec`): see §14's
//! rejection — the driver's own words are now rendered where the wound is, so
//! there is even less reason to ask the operator to re-create it.

use std::path::Path;

use crate::git_tree::{Ending, Framing, Settled};
use crate::login::auth::AuthFailure;

/// The two readings that excuse a newest step (bl-776a), split off on that
/// seam (bl-6816).
mod grace;
pub(super) use grace::{driven, in_flight_window, young};

/// The sentence yog renders at the wound — the §7.3 rendered fact for this
/// class. Used verbatim beside the Steps row and composed into the §11
/// Altitude-1 banner, so both surfaces say one thing.
pub const NO_RESPONSE: &str = "driver produced no response";

/// The same, for the §4.4 output-limit class (bl-fb87). It names what happened
/// to the **turn**, not to the transport, because the transport is the half
/// the framing badge already reports and the half that went fine.
pub const OUTPUT_LIMIT: &str = "output limit ended the turn";

/// What the banner adds when the step's own `stderr.log` is empty too — the
/// honest end of the trail, said outright rather than pointing somewhere that
/// has nothing either.
const MUTE: &str = "and its stderr.log is empty too — nothing on disk says why";

/// How the banner introduces the adapter's words. It used to name
/// `stderr.log` (bl-55d8), which became a false pointer once a failed tail's
/// `error` event could be the words (bl-6816) — those live in `response.json`
/// and the `stderr.log` beside them is empty. The class and the words cross
/// the wire without the file (the bl-015b wire rule), so the sentence names the
/// speaker, which is true of both, and the step's records say where.
const SPOKE: &str = "the adapter said:";

/// What the banner adds for the output-limit class: what the operator is
/// looking at, what survived it, and the two acts that answer it.
///
/// It names Nudge in order to **retire** it, because §8.2 offers Nudge on
/// every other resting conversation and a control that silently disappears
/// reads as a bug. Linked litany derives `NothingDue` from a tool-free
/// assistant tail and exits without creating a step, so the honest sentence is
/// that the gesture cannot help and which one can — never a blind retry, and
/// never a new verb (bl-fb87).
///
/// **Since litany 0.0.11 it also says what did NOT happen** (bl-ebef, upstream
/// bl-155f/bl-ecf9). The cut is now a named failure (`Error::OutputTruncated`):
/// the staging sink is never sealed, so *nothing is committed and no tool call
/// is run*, and the turn is a truncation rather than a short answer. That is
/// the operator's first question about a cut-off turn, and it changes the
/// remedy — `max_output_tokens:` in the role's `providers.yaml`, or a smaller
/// ask, both of which litany's own error names, because re-sending the same
/// request against the same ceiling is cut at the same byte.
const CUT_OFF: &str = "the reply stops where the model's output budget ran out, so nothing \
     more is coming — and nothing was committed: no entry was written and no tool call \
     was run. Nudge cannot resume it. Raise the role's max_output_tokens with \
     /config, or send a message asking for less, to carry it on.";

/// The §11 banner's leading mark. Never the only carrier — the sentence beside
/// it states the fact in words (§11 glyph doctrine).
const ALARM: &str = "⚠";

/// The §7.3 wound, its class **and its reason** — four readings of one
/// derivation, never a stored flag (§5.1 #13).
///
/// The two no-response arms are separate rather than an `Option<String>`
/// because a wound with nothing to say is a real, distinct answer (a SIGKILL
/// mid-call leaves an empty `stderr.log`), and `Some("")` would spell it as a
/// wound whose words are blank — one fact with two encodings, which is how
/// they drift.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Wound {
    /// Not a wound: the step answered whole, or it settled, or a driver is
    /// still filling it.
    #[default]
    None,
    /// The driver produced nothing and left no words behind.
    Mute,
    /// The driver produced nothing, and the adapter said why — the in-band
    /// `error` event's message for a failed tail (bl-6816), or the tail of the
    /// step's `stderr.log` for an empty one (bl-55d8), verbatim.
    Spoke(String),
    /// The output limit ended the turn (§4.4, bl-fb87). It carries no reason
    /// of its own: the reason IS the class, stated by the canonical finish
    /// reason rather than recovered from anybody's stderr.
    OutputLimit,
    /// The provider refused the call (§8.3, bl-015b). It carries the §8.3
    /// three-state answer whole — refused on this row, or refused with no
    /// derivable row — because that answer is [`AuthFailure`]'s entire
    /// subject and a row of this arm's own would be the second spelling that
    /// drifts. [`AuthFailure::No`] never rides here: the arm is built only
    /// from a classification that is [`offered`](AuthFailure::offered).
    Refused(AuthFailure),
}

impl Wound {
    /// Is this step the wound? The §11 Altitude-1 banner's gate and the Steps
    /// row's badge both ask exactly this and nothing finer.
    pub fn wounded(&self) -> bool {
        !matches!(self, Wound::None)
    }

    /// The whole §7.3 rendered fact, in words — glyph, the class, and the
    /// reason. One home, so the banner cannot drift from what the derivation
    /// found, and so the sentence is assertable without a frame. `Wound::None`
    /// has no sentence: the caller gates on [`wounded`](Self::wounded).
    pub fn banner(&self) -> String {
        match self {
            Wound::None => String::new(),
            Wound::Mute => format!("{ALARM} {NO_RESPONSE} — {MUTE}"),
            Wound::Spoke(words) => format!("{ALARM} {NO_RESPONSE} — {SPOKE} {words}"),
            Wound::OutputLimit => format!("{ALARM} {OUTPUT_LIMIT} — {CUT_OFF}"),
            // The sentence is §8.3's, not a fourth one built here: the
            // classification that decides this arm already owns the wording,
            // and one home is the whole reason the arm wraps the answer.
            Wound::Refused(auth) => auth.banner(),
        }
    }
}

/// Read one step's wound from its own bytes. The **refusal is asked first**
/// and its answer is [`crate::login::auth::classify`]'s, unchanged: a provider
/// that said no settled the step with an error event — the same shape the
/// unanswered class below reads since bl-6816, so the **order is the rule**:
/// a refusal is the narrower reading of that shape and carries its own
/// remedy (§8.3), and every other failed tail falls through to the wider
/// one. What `classify` cannot know
/// is the provider **row** — that needs the agent's governing config, one git
/// read for the whole view — so it answers `Unrouted` here and
/// `steps_view`'s own `route_auth` upgrades it.
///
/// `response`, `meta_present` and `settled` are the reads
/// [`summarize`](super::summarize) already made — `meta_present` is the
/// *existence* of `meta.json`, not its parse, since a malformed meta still
/// means the step settled, and `settled` is the §4.4 classifier's reading of
/// the same response bytes (never a second walk, §15 Y13).
///
/// **Unanswered** is a step that never settled (no `meta.json`) and whose
/// response is either empty or a `Failed` tail — every attempt ended on an
/// in-band `error` (bl-6816: a DNS failure, three times over). litany writes
/// `meta.json` only after a call returns, so both shapes say the same thing:
/// no answer came and nothing was committed. A `Killed` tail *with* bytes is
/// a mid-stream kill and stays the framing's to say.
///
/// The **reason** is [`crate::git_tree::failure`]'s answer for this step — the
/// in-band `error` event for a failed tail, the adapter's `stderr.log` tail
/// for an empty one — said whole by [`crate::git_tree::said`]. The agent
/// row's `failed: …` is the same function on the latest step, trimmed to a
/// clause, so the two surfaces cannot say different things. It is **gated on
/// the predicate**: an ordinary step pays one comparison and no syscall.
pub(super) fn read(step: &Path, response: &[u8], meta_present: bool, settled: Settled) -> Wound {
    let refusal = crate::login::auth::classify(response);
    if refusal.offered() {
        return Wound::Refused(refusal);
    }
    if settled.ending == Ending::OutputLimit {
        return Wound::OutputLimit;
    }
    let unanswered = response.is_empty() || settled.framing == Framing::Failed;
    if meta_present || !unanswered {
        return Wound::None;
    }
    match crate::git_tree::failure(step, response, settled) {
        Some(raw) => Wound::Spoke(crate::git_tree::said(&raw)),
        None => Wound::Mute,
    }
}

/// The agent's **latest** step's wound — the §11 Altitude-1 banner's input,
/// read off an already-built [`super::StepsView`] (the one owner of the
/// per-step reading) exactly as the Login banner reads its own. It takes the
/// view, not the disk: the shell declares one standing `Query::Steps` that this
/// banner and the Steps tab share (REMOTE §9.7, bl-13f9), and a predicate that
/// re-read the whole steps tree per frame was the chat pane's frame-time cost.
pub fn latest_wound(steps: &super::StepsView) -> Wound {
    steps.steps.last().map_or(Wound::None, |s| s.wound.clone())
}
