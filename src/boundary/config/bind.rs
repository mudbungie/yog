//! **One conversation's own binding, judged before it is written** (§9.4;
//! REMOTE §9.29, bl-2ee3): the gate that stands ahead of `litany model`.
//!
//! In the config family because it answers the family's question — which
//! provider row and model a model call goes through — and passes the family's
//! gate: [`model_pick::pick::gate`](crate::model_pick::pick::gate), over the
//! rows of the workspace the conversation lives in, exactly as
//! [`pick_model`](super::pick_model) judges a role's pointer. litany checks
//! neither the row nor the id (they are brazen's facts, it says), so without
//! the gate a pick refused for a workspace would be accepted for a
//! conversation and die at its next step.
//!
//! **Nothing on a lineage is written.** The mark is a standing ref; no config
//! commit is made, so no other conversation's next step reads anything new —
//! which is the whole of what separates this from the pick. A clear gates
//! nothing: taking a binding away cannot name a dead row.

use std::path::Path;

use crate::boundary::dispatch::Deps;
use crate::config_edit::brazen::{BzRunner, RealBzRunner};
use crate::model_pick::Binding;

/// Judge the pointer a set names against the rows of `workspace`, in the
/// pick's own words. The verb itself is the chokepoint's to run.
pub(in crate::boundary) fn gate(
    deps: &Deps,
    workspace: &Path,
    binding: Option<&Binding>,
) -> Result<(), String> {
    let Some(b) = binding else {
        return Ok(());
    };
    let table = RealBzRunner::resolve(&super::wall_env(deps, workspace)).providers();
    let table = super::far::judged(deps, workspace, table, &[&b.provider]);
    crate::model_pick::pick::gate(&table, &b.provider, &b.model).map_err(|e| e.to_string())
}
