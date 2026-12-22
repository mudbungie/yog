//! The §9.4 model mark's envelopes (REMOTE §9.29, bl-2ee3) — one
//! conversation's own provider, model, effort and priority lane, in its own
//! family file beside [`workflow`](super::workflow), whose shape it takes.
//!
//! **Two ops for one variant**: the op token IS the direction, so a clear can
//! never read as a set that lost its fields. **The set carries all four
//! fields, every time** — litany's mark is a whole binding, an absent knob on
//! it means *none requested*, and a set that defaulted one would be the
//! boundary turning a setting off that the seat merely forgot to restate. So
//! `effort` is read as its key (`null` is no level, the `effort` op's own
//! spelling) and `priority` as a required boolean.

use serde_json::{Map, Value, json};

use super::fields::{bool_of, opt_str_of};
use super::{Action, str_of};
use crate::model_pick::{Binding, Effort, LEVELS};

/// The set: `{"op": "binding", "workspace", "agent", "provider", "model",
/// "effort", "priority"}`.
pub(crate) const BINDING: &str = "binding";
/// The clear: `{"op": "clear-binding", "workspace", "agent"}`.
pub(crate) const CLEAR: &str = "clear-binding";

/// One mark gesture as its envelope: the set states the four, the clear
/// carries none of them.
pub(super) fn encode(workspace: &str, agent: &str, binding: Option<&Binding>) -> Value {
    match binding {
        Some(b) => json!({ "op": BINDING, "workspace": workspace, "agent": agent,
                           "provider": b.provider, "model": b.model,
                           "effort": b.effort.map(|level| level.as_str()),
                           "priority": b.priority }),
        None => json!({ "op": CLEAR, "workspace": workspace, "agent": agent }),
    }
}

/// The inverse. The level is read **strictly** against the closed vocabulary,
/// the `effort` op's own rule: a word outside it is a codec that has drifted.
pub(super) fn decode(op: &str, o: &Map<String, Value>) -> Result<Action, String> {
    let binding = if op == BINDING {
        if !o.contains_key("effort") {
            return Err(format!("{BINDING}: missing field \"effort\""));
        }
        let effort = match opt_str_of(o, "effort")? {
            None => None,
            Some(word) => Some(Effort::parse(&word).ok_or_else(|| {
                format!("{BINDING}: effort must be one of {LEVELS} or null, got {word:?}")
            })?),
        };
        Some(Binding {
            provider: str_of(o, "provider")?,
            model: str_of(o, "model")?,
            effort,
            priority: bool_of(o, "priority")?,
        })
    } else {
        None
    };
    Ok(Action::Binding {
        workspace: str_of(o, "workspace")?,
        agent: str_of(o, "agent")?,
        binding,
    })
}
