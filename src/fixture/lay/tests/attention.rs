//! **What the queue carries, read off a laid world** (bl-778e).
//!
//! A turn that merely came to rest is not an ask: the queue holds a flag, a
//! failure the loop cannot mend, a question put to the operator — and nothing
//! else. Proved through the production derivation and
//! the production queue answer (`Query::Attention`'s own rows), over the trees
//! `yog fixture` lays, so a seat dialling the same state sees the same answer.

use super::*;
use crate::boundary::answer::queue::{QueueRow, queue};
use crate::ui_state::UiState;

const ORIGIN: i64 = 2_000_000_000;

/// The queue a server booted on the laid `state` answers, with nothing seen.
fn rows(state: &str) -> Vec<QueueRow> {
    let (_tmp, places, _) = laid(state, ORIGIN);
    let ws = places.workspace(roster::WORKSPACE);
    let tree = crate::git_tree::GitTree::from_repo(&ws).expect("derive");
    let snap = crate::boundary::tests::snapshot(&ws, roster::WORKSPACE, tree.agents, vec![]);
    queue(
        &snap,
        &UiState::open(PathBuf::from("/nonexistent/ui.json")),
        ORIGIN,
    )
}

/// After a plain turn ends the queue is empty: the rest is the row's
/// `quiescent` state, never an ask.
#[test]
fn a_turn_that_came_to_rest_is_not_on_the_queue() {
    assert_eq!(rows("settings"), vec![]);
}

/// And a failure the loop cannot mend is, both arms of the wound.
#[test]
fn a_failure_is_on_the_queue() {
    let got = rows("wound");
    let agents: Vec<&str> = got.iter().map(|r| r.agent.as_str()).collect();
    assert_eq!(agents.len(), 2, "{got:?}");
    assert!(agents.contains(&"c-101") && agents.contains(&"c-102"));
    for row in &got {
        assert_eq!(row.state, crate::git_tree::AgentState::Stopped);
        assert_eq!(row.signals, vec![crate::attention::AttentionKind::Stopped]);
    }
}
