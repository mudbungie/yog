//! Ref-derived agent marks (§2.6, §6, ARCH §8, §3.3 — the `refs/litany/*` set).
//!
//! Four orthogonal marks, each a git ref keyed by agent id, read once per
//! `from_repo` tick and carried to the view-model as **ref oids** (not mere
//! membership booleans): the attention model (DESIGN §6) seen-gates each
//! signal on its evidence oid — a moved ref re-notifies (§4.1).
//!
//! litany's seam owns a fifth namespace, `refs/litany/held/`, for a call a
//! control parked. yog's control never answers `hold` (bl-42c7), so nothing
//! here reads it.
//!
//! - **conflicted** — `refs/litany/conflicted/<id>`: a child's work-product
//!   transfer failed to apply and was declined loudly (§2.6).
//! - **budget-exhausted** — `refs/litany/budget-exhausted/<id>`: the agent
//!   tree hit a spend ceiling (§6).
//! - **abandoned** — `refs/litany/abandoned/<id>`: a policy assertion that a
//!   stopped branch will not be retried (ARCH §8 `mark_abandoned`); it
//!   suppresses the stop-attention signal (§6 rule 2).
//! - **notify** — `refs/litany/notify/<id>`: the branch asked the UI to
//!   raise a user-facing notification (ARCH §8 `notify_ui`, §6 rule 1).
//!
//! Derived from `git for-each-ref`, never stored (PRINCIPLES "Single
//! source of truth"). Every namespace keys off the raw agent id (no
//! `agents/` prefix), matching the harness's ref writers.

use super::cmd::for_each_ref_under;
use super::{Agent, GitTreeError};
use std::collections::HashMap;
use std::path::Path;

const CONFLICTED_PREFIX: &str = "refs/litany/conflicted/";
const BUDGET_PREFIX: &str = "refs/litany/budget-exhausted/";
const ABANDONED_PREFIX: &str = "refs/litany/abandoned/";
const NOTIFY_PREFIX: &str = "refs/litany/notify/";

/// The mark maps for a workspace: four `agent-id -> ref oid` (a membership
/// query is `oid.is_some()`; the oid itself is the §6 watermark evidence).
#[derive(Debug, Default)]
pub(super) struct Marks {
    conflicted: HashMap<String, String>,
    budget: HashMap<String, String>,
    abandoned: HashMap<String, String>,
    notify: HashMap<String, String>,
}

impl Marks {
    pub(super) fn from_repo(git_dir: &Path) -> Result<Self, GitTreeError> {
        Ok(Self {
            conflicted: oids_under(git_dir, CONFLICTED_PREFIX)?,
            budget: oids_under(git_dir, BUDGET_PREFIX)?,
            abandoned: oids_under(git_dir, ABANDONED_PREFIX)?,
            notify: oids_under(git_dir, NOTIFY_PREFIX)?,
        })
    }

    pub(super) fn conflicted_oid(&self, agent_id: &str) -> Option<String> {
        self.conflicted.get(agent_id).cloned()
    }

    pub(super) fn budget_oid(&self, agent_id: &str) -> Option<String> {
        self.budget.get(agent_id).cloned()
    }

    pub(super) fn abandoned_oid(&self, agent_id: &str) -> Option<String> {
        self.abandoned.get(agent_id).cloned()
    }

    pub(super) fn notify_oid(&self, agent_id: &str) -> Option<String> {
        self.notify.get(agent_id).cloned()
    }
}

/// A `refs/litany/*` mark an agent **wears** — the durable fact, as opposed to
/// the [attention signal](crate::attention) it may be gating. One variant per
/// namespace this module reads, so the set is closed and total: a mark cannot be
/// added to [`Marks`] without a variant, and a variant cannot exist without the
/// words [`crate::theme::mark_badge`] gives it. Ordered as §6 orders its rules
/// (notify, budget, conflict) with the non-attention `abandoned` last, so every
/// seat paints marks in one order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentMark {
    Notified,
    BudgetExhausted,
    Conflicted,
    Abandoned,
}

impl Agent {
    /// Every mark this agent wears, in §6 badge order (DESIGN §6, §11).
    ///
    /// The marks are read from refs, never stored, and are **not** seen-gated:
    /// acknowledging an attention signal moves a `ui.json` watermark and leaves
    /// the ref exactly where it was, which is what makes this the carrier §6
    /// promises — *"acknowledging it clears the signal, not the fact"*. Derived
    /// on demand from the oids already on the view-model, so there is nothing to
    /// keep in sync.
    pub fn marks(&self) -> Vec<AgentMark> {
        [
            (self.notify_oid.is_some(), AgentMark::Notified),
            (self.budget_oid.is_some(), AgentMark::BudgetExhausted),
            (self.conflicted_oid.is_some(), AgentMark::Conflicted),
            (self.abandoned_oid.is_some(), AgentMark::Abandoned),
        ]
        .into_iter()
        .filter_map(|(worn, mark)| worn.then_some(mark))
        .collect()
    }
}

fn oids_under(git_dir: &Path, prefix: &str) -> Result<HashMap<String, String>, GitTreeError> {
    let out = for_each_ref_under(git_dir, prefix)?;
    Ok(parse_oids(&out, prefix))
}

/// Strip `prefix` off each `<refname> <oid>` line, yielding the
/// `agent-id -> oid` map. Lines that don't match the namespace, carry no
/// oid, or strip to an empty id contribute nothing.
fn parse_oids(stdout: &[u8], prefix: &str) -> HashMap<String, String> {
    String::from_utf8_lossy(stdout)
        .lines()
        .filter_map(|line| {
            let (refname, oid) = line.trim().split_once(' ')?;
            let id = refname.strip_prefix(prefix)?;
            (!id.is_empty()).then(|| (id.to_string(), oid.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests;
