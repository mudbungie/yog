//! The **trail fold** (VISION §4.9's fifth rung, §4.11 item 7): the
//! per-conversation floors, read back out of `ops.jsonl`. Later rows supersede
//! earlier ones for the same conversation — the log is append-only, so the
//! fold is the state, and no fourth durable artifact exists.
//!
//! One row grammar:
//!
//! ```text
//! ["yog-control","floor",<conversation>,"raise"|"lower"]
//! ```
//!
//! **A raised floor refuses every class above read** over the conversation and
//! its whole descent (bl-42c7). It used to park those calls for an answer;
//! nothing parks now, so the floor's meaning is the plain one — *this
//! conversation acts on nothing until the floor is lowered* — and the model is
//! told so in band. Any other `yog-control` row on an older trail (the answer
//! rows a parked call once earned) reads as nothing.

use std::collections::HashMap;

use super::Ruling;
use crate::control::classify::{self, Effect};
use crate::control::wire::Request;
use crate::opslog::{OpEntry, YOG_CONTROL};

/// The ops-row verb naming a per-conversation floor, raised or lowered.
const FLOOR: &str = "floor";
/// The floor's two states, as its row spells them.
const RAISE: &str = "raise";
const LOWER: &str = "lower";

/// The floors that stand, folded from the trail.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Floors {
    floors: HashMap<String, bool>,
}

impl Floors {
    /// Fold every floor row in `entries`, oldest first.
    pub fn fold(entries: &[OpEntry]) -> Floors {
        let mut floors = HashMap::new();
        for entry in entries {
            let words: Vec<&str> = entry.argv.iter().map(String::as_str).collect();
            if let [YOG_CONTROL, FLOOR, conv, state @ (RAISE | LOWER)] = words.as_slice() {
                floors.insert((*conv).to_owned(), *state == RAISE);
            }
        }
        Floors { floors }
    }

    /// Whether a floor stands over `agent_id` — its own conversation's, or that
    /// of any ancestor in its hyphenated descent.
    pub fn floored(&self, agent_id: &str) -> bool {
        self.floors
            .iter()
            .any(|(conv, raised)| *raised && (agent_id == conv || descends(agent_id, conv)))
    }

    /// The ruling for one invocation: a refusal under a raised floor for every
    /// class above read, else the workspace's table. One answer on every leg —
    /// the server's own tools and a routed machine's are judged alike.
    ///
    /// The compaction procedure's own pair is never floored (bl-a821): it is
    /// machinery, not the agent's act, and refusing it would leave the
    /// floored conversation unable to compact.
    pub fn ruling(
        &self,
        request: &Request,
        effect: Effect,
        policy: &super::super::policy::Policy,
    ) -> Ruling {
        if effect > Effect::Read
            && !classify::checkpoint(&request.name)
            && self.floored(&request.agent_id)
        {
            return Ruling::Refuse;
        }
        policy.ruling(effect)
    }
}

/// Whether `agent_id` is a descendant of `conv` — the hyphenated descent litany
/// mints, so a longer name that merely starts with the same letters is another
/// agent entirely.
fn descends(agent_id: &str, conv: &str) -> bool {
    agent_id
        .strip_prefix(conv)
        .is_some_and(|rest| rest.starts_with('-'))
}

#[cfg(test)]
mod tests;
