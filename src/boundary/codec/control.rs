//! The capability family's half of the [`codec`](super) (VISION §4.11, §8.6):
//! the floor's two ops. Split from the top-level codec beside the §4.9
//! monitor's own half, per §12's line budget.
//!
//! The `answer` op this file once read is retired (bl-42c7, REMOTE §3.2): no
//! call parks, so there is nothing to answer, and a seat that still sends it
//! is refused by name like any op this server does not know.

use serde_json::{Map, Value, json};

use super::{Action, Gesture, str_of};

/// One floor gesture as its envelope (VISION §4.9's fifth rung). **Two ops for
/// one variant**, exactly as the monitor's arm and disarm are: raising and
/// lowering are two instructions, and a boolean field would make the second one
/// the absence of the first.
pub(super) fn encode_floor(workspace: &str, agent: &str, raised: bool) -> Value {
    let op = if raised { "revoke" } else { "restore" };
    json!({ "op": op, "workspace": workspace, "agent": agent })
}

/// The inverse. `op` is already known to be one of the two; the direction it
/// names is the whole difference between them.
pub(super) fn decode_floor(op: &str, o: &Map<String, Value>) -> Result<Gesture, String> {
    Ok(Gesture::Act(Action::Floor {
        workspace: str_of(o, "workspace")?,
        agent: str_of(o, "agent")?,
        raised: op == "revoke",
    }))
}
