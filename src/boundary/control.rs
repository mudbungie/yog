//! The capability boundary's executors (VISION §4.11, DESIGN §8.6): the
//! per-conversation floor's writer, the detached drive the §8.2 nudge spends,
//! and the confinement-required birth gate.
//!
//! The control itself writes nothing. Nothing here answers a parked
//! invocation, because nothing parks (bl-42c7): a call passes or is refused in
//! band, and the model asks the operator in prose.
//!
//! **No enforcement path calls stop.** `litany stop` mid-tool-window wedges the
//! branch permanently (litany bl-b98d), so declining is in-band — never a kill.

use std::path::Path;

/// The releasing driver launch, shared with the §8.2 nudge — its own file
/// because it is a *launch*, not a judgment: nothing in it reads a mark, a row
/// or a policy.
mod drive;
pub(super) use drive::advance;

/// The family's one writer — the §4.9 fifth rung's per-conversation floor
/// (bl-94b4): **standing policy** for a whole descent, one row, nothing
/// launched.
mod floor;
pub(super) use floor::set_floor;

/// The §4.11 item-8 **confinement gate**: a workspace whose live policy
/// declares `confinement: required` fires a drone only where the platform's
/// one backend proves itself at this very birth — the derivation, the probe
/// and the refusal all live in [`crate::control::confine`]; this is the doors'
/// name for them. On Linux the backend is bubblewrap and a passing probe means
/// the fired spawn runs wrapped (the doors fold the wrapper on); everywhere
/// else, and wherever the probe fails, the standing refusal names exactly why.
/// Never a silent fallback, and no UI affordance for an absent layer — the
/// only surface it earns is the refusal.
///
/// Severable in both directions: absent, the gate is a no-op with nothing
/// configured; present, removing the line removes the policy, not the code.
pub(super) fn confinement_gate(workspace: &Path) -> Result<(), String> {
    crate::control::confine::gate(workspace)
}

#[cfg(test)]
mod tests;
