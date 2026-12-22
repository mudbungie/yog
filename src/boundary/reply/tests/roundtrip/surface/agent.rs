//! The conversation-addressed answers that are **one object rather than a
//! listing**: the §11 seat's own view of its selection (REMOTE §9.4, bl-1eb0)
//! and the policy that selection resolves (bl-13f9). Their own file beside
//! the rest of the family, on the seam their spellings already take — a flat
//! envelope of scalars, never a `rows` array.
//!
//! Two fixtures each, because every optional key on both payloads is
//! absent-not-null: an agent wearing every §6 mark with a class in flight, a
//! full live mark and a strip, and one at rest wearing none (the arm where
//! `marks`, `flight`, `seats` and `strip` are keys the encoder declines to
//! write at all), and a conversation following its lineage beside one held on
//! its fork commit by a divergence, which is the arm where `follows` is the
//! key the encoder writes as null and the count rides in its place.

use super::super::super::super::Reply;
use crate::boundary::answer::agent::AgentView;
use crate::config_edit::branch::GoverningConfig;
use crate::config_edit::branch::model_mark::RoleBinding;
use crate::config_edit::branch::workflow_mark::WorkflowMark;
use crate::git_tree::{AgentMark, AgentState};
use crate::nav::convs::{Doing, Flight, FlightStrip, Seat};

fn seat(name: &str, doing: Doing) -> Seat {
    Seat {
        name: name.to_owned(),
        doing,
    }
}

pub(super) fn agent() -> Vec<Reply> {
    vec![
        Reply::Agent(AgentView {
            agent_id: "r-0-c-1".to_owned(),
            root: "r-0".to_owned(),
            ancestors: vec!["r-0".to_owned()],
            name: "pennant".to_owned(),
            display_only: true,
            tip: "a".repeat(40),
            state: AgentState::InFlight,
            refused: false,
            failure: None,
            // Every arm of the mark table, so a transposed token cannot pass.
            marks: vec![
                AgentMark::Notified,
                AgentMark::BudgetExhausted,
                AgentMark::Conflicted,
                AgentMark::Abandoned,
            ],
            flight: Some(Flight::Tools),
            present: true,
            nudgeable: false,
            stoppable: true,
            stop_children: true,
            // Every arm of the §5.1 #28b doing table, so a transposed token
            // cannot pass here either.
            seats: vec![
                seat("pennant", Doing::Waiting),
                seat("kid-a", Doing::Thinking),
                seat("kid-b", Doing::Inference),
                seat("kid-c", Doing::Tools),
                seat("kid-d", Doing::Idle),
            ],
            strip: Some(FlightStrip {
                class: Flight::Tools,
                facts: "Bash · 5s".to_owned(),
            }),
            // The §3.5 figure and the §5.1 #35 fullness (bl-b4b5), both stated.
            spend: crate::spend::Figure {
                tokens: crate::budgets::BudgetSpend {
                    input_tokens: 120,
                    ..crate::budgets::BudgetSpend::default()
                },
                cost: Some(crate::spend::Cost {
                    micro_usd: 4_000_000,
                    unpriced_tokens: 1,
                }),
                attribution: crate::spend::Attribution::Conversations(3),
            },
            context: Some(crate::context::Fullness {
                model: "claude-x".to_owned(),
                prompt_tokens: 4_000,
                window: 200_000,
            }),
        }),
        Reply::Agent(AgentView {
            agent_id: "r-0".to_owned(),
            root: "r-0".to_owned(),
            ancestors: vec![],
            name: "r-0".to_owned(),
            display_only: false,
            tip: String::new(),
            state: AgentState::Stopped,
            // The other side of the pair the corpus must carry: a rest the
            // operator did not cause (bl-b43b).
            refused: true,
            // …with the words behind it (bl-9b88): the corpus must carry the
            // sentence, not only the class.
            failure: Some("no credential for provider row \"work\"".to_owned()),
            marks: vec![],
            flight: None,
            present: false,
            nudgeable: false,
            stoppable: false,
            stop_children: false,
            seats: vec![],
            strip: None,
            // The other arm of each: an unpriced figure, and a conversation
            // nothing measured can be said about.
            spend: crate::spend::Figure {
                tokens: crate::budgets::BudgetSpend::default(),
                cost: None,
                attribution: crate::spend::Attribution::Workspace,
            },
            context: None,
        }),
    ]
}

/// One role assignment, as the binding beside the governing commit carries it.
fn role(
    role: &str,
    provider: &str,
    model: &str,
    effort: Option<&str>,
    priority: bool,
) -> crate::model_pick::RoleModel {
    crate::model_pick::RoleModel {
        role: role.to_owned(),
        provider: provider.to_owned(),
        model: model.to_owned(),
        effort: effort.map(str::to_owned),
        priority,
    }
}

/// The governing answer's three arms (bl-13f9, bl-e654, bl-b680): followed
/// with a mark, held with a mark the lineage advanced past, and unmarked —
/// and the binding's three beside them (bl-2ee3): the conversation's own, none
/// to state, and its role's.
pub(super) fn governing() -> Vec<Reply> {
    vec![
        // A standing workflow mark beside the followed tip (bl-b680): held by
        // an ancestor, on a commit a lineage still stands on.
        Reply::Governing {
            config: GoverningConfig {
                oid: "b".repeat(40),
                short_oid: "bbbbbbbb".to_owned(),
                governance: crate::config_edit::branch::Governance::Follows("default".to_owned()),
                files: vec!["workflow.yaml".to_owned(), "souls/base.md".to_owned()],
            },
            workflow_mark: Some(WorkflowMark {
                holder: "r-0".to_owned(),
                oid: "d".repeat(40),
                short_oid: "dddddddd".to_owned(),
                lineage: Some("strict".to_owned()),
            }),
            binding: Some(RoleBinding {
                row: role("worker", "codex", "gpt-5.4", Some("high"), true),
                marked: true,
            }),
        },
        // The held case (bl-e654): diverged lineages reach the conversation,
        // so it follows none, `follows` is the key the encoder writes as null,
        // and the count is what rides in its place. Its mark pins a commit
        // the lineage has advanced past, so `lineage` is null too.
        Reply::Governing {
            config: GoverningConfig {
                oid: "c".repeat(40),
                short_oid: "cccccccc".to_owned(),
                governance: crate::config_edit::branch::Governance::Held {
                    diverged_lineages: 2,
                },
                files: vec![],
            },
            workflow_mark: Some(WorkflowMark {
                holder: "r-0-c-1".to_owned(),
                oid: "e".repeat(40),
                short_oid: "eeeeeeee".to_owned(),
                lineage: None,
            }),
            binding: None,
        },
        // The general path: no mark anywhere on the descent, which is what
        // every unmarked conversation answers and the key the encoder writes
        // as null.
        Reply::Governing {
            config: GoverningConfig {
                oid: "b".repeat(40),
                short_oid: "bbbbbbbb".to_owned(),
                governance: crate::config_edit::branch::Governance::Follows("default".to_owned()),
                files: vec![],
            },
            workflow_mark: None,
            binding: Some(RoleBinding {
                row: role("reviewer", "anthropic", "claude-sonnet-5", None, false),
                marked: false,
            }),
        },
    ]
}
