//! **The binding a conversation's model calls run on, read** (§9.4; REMOTE
//! §9.29, bl-2ee3; litany ARCH §4.3 *The model mark*, upstream bl-246f) — the
//! third per-agent fact this tree ports rather than scrapes, on
//! [`workflow_mark`](super::workflow_mark)'s precedent exactly.
//!
//! A role's `(provider row, model id)` pointer and its `effort` / `priority`
//! knobs live in the followed config commit's `providers.yaml`, so every
//! conversation on a lineage runs the same four. litany's per-agent override
//! is the **standing** ref `refs/litany/model/<agent>`: a blob carrying those
//! four fields, overlaid on the role's entry at every step boundary. This is a
//! faithful port of litany's `prompt/resolve/model_source.rs::resolve_binding`
//! — its `workspace` module is crate-private and the verb's read mode answers
//! one prose line — so both sides run the same git reads against the same
//! ref, which is the one place the fact lives.
//!
//! **The mark is whole, and so is the answer.** A mark replaces all four
//! fields: an `effort` or `priority` it does not carry is *none requested*,
//! never *the lineage's*. So this reads either the mark or the role's entry
//! and never mixes them, and says which one answered.
//!
//! **No descent walk** — the difference from the workflow mark, and litany's
//! own: a workflow governs a tree, a model pick is about one conversation, and
//! a child's role has its own entry. This asks about exactly the id it is
//! handed.
//!
//! **The blob is four scalar lines, and it is read as four scalar lines.**
//! litany writes the mark through its YAML serializer as a flat mapping of
//! `provider`, `model`, `effort` and `priority`; yog links no YAML reader
//! (`model_pick::grammar`), so each is found by its column-0 key, with the one
//! quoting that serializer applies to a string that would otherwise read as
//! another type undone. A blob that does not carry the pair is a ref somebody
//! wrote by hand: it is not a binding yog can state, so the role's entry is
//! answered — and litany refuses that conversation's next step in its own
//! words, which is where an operator reads it.

use super::config_file;
use crate::git_tree::{AGENT_REF_PREFIX, GitTreeError, REPO_DIR, blob};
use crate::model_pick::grammar::{EFFORT, MODEL, PRIORITY, PROVIDER, roles};
use crate::model_pick::{PROVIDERS, RoleModel};
use std::path::Path;

/// litany's mark namespace for the model override (ARCH §4.3).
const MODEL_REF: &str = "refs/litany/model/";

/// What a conversation's next model call runs on, and where that came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleBinding {
    /// The role the conversation runs as, and the four fields in force.
    pub row: RoleModel,
    /// `true` when the conversation's own mark answered; `false` when the
    /// role's entry on the config it follows did.
    pub marked: bool,
}

/// The binding `agent` runs on, against the config commit `config` it
/// resolves: its standing mark when one stands, else its role's entry in that
/// commit's `providers.yaml`, else `None` — a role the config does not
/// declare, which a mark cannot stand in for either (litany refuses the step).
/// Only a git that cannot be spawned refuses here.
pub fn read(
    workspace: &Path,
    agent: &str,
    config: &str,
) -> Result<Option<RoleBinding>, GitTreeError> {
    let branch = format!("{AGENT_REF_PREFIX}{agent}");
    let role = crate::tool_host::grant::role(workspace, agent, &branch);
    let mark = blob(&workspace.join(REPO_DIR), &format!("{MODEL_REF}{agent}"))?
        .and_then(|bytes| marked(&String::from_utf8_lossy(&bytes), &role));
    if let Some(row) = mark {
        return Ok(Some(RoleBinding { row, marked: true }));
    }
    let text = config_file(workspace, config, PROVIDERS)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default();
    Ok(roles(&text)
        .into_iter()
        .find(|row| row.role == role)
        .map(|row| RoleBinding { row, marked: false }))
}

/// A mark's bytes as the binding they state, or `None` when they do not carry
/// the pair.
fn marked(text: &str, role: &str) -> Option<RoleModel> {
    let field = |name: &str| {
        text.lines().find_map(|line| {
            let value = line.strip_prefix(name)?.strip_prefix(':')?;
            Some(plain(value.trim()))
        })
    };
    Some(RoleModel {
        role: role.to_owned(),
        provider: field(PROVIDER)?,
        model: field(MODEL)?,
        effort: field(EFFORT),
        priority: field(PRIORITY).is_some_and(|value| value == "true"),
    })
}

/// One scalar with its quoting undone: a single-quoted value drops its quotes
/// and un-doubles the quote inside it, a double-quoted one drops its quotes,
/// and a plain one stands.
fn plain(value: &str) -> String {
    let inside = |quote: char| {
        value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
    };
    if let Some(single) = inside('\'') {
        return single.replace("''", "'");
    }
    inside('"').unwrap_or(value).to_owned()
}

#[cfg(test)]
mod tests;
