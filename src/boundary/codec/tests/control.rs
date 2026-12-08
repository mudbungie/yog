//! The §8.6 capability family's envelope: the floor's two ops, and the
//! retired `answer` op refused by name.

use super::*;

/// The family's values: the floor in both directions.
pub(super) fn surface() -> Vec<Gesture> {
    let mut out = Vec::new();
    for raised in [true, false] {
        out.push(Gesture::Act(Action::Floor {
            workspace: "ws".into(),
            agent: "c-1".into(),
            raised,
        }));
    }
    out
}

/// bl-42c7, REMOTE §3.2: the `answer` op is retired, so a seat that still
/// sends it hears what any unknown op hears — a refusal naming it.
#[test]
fn the_retired_answer_op_is_refused_by_name() {
    let refused = decode(&serde_json::json!({
        "op": "answer", "workspace": "ws", "agent": "c-1",
        "verdict": "pass", "scope": "call"
    }))
    .expect_err("no call parks, so nothing reads an answer");
    assert!(refused.contains("answer"), "{refused}");
}

/// The §4.9 fifth rung: two ops for one variant, because raising and lowering
/// are two instructions — and the direction is the op, never a field a caller
/// could omit into the wrong one.
#[test]
fn the_floor_spells_its_direction_as_the_op() {
    for raised in [true, false] {
        let gesture = Gesture::Act(Action::Floor {
            workspace: "ws".into(),
            agent: "c-1".into(),
            raised,
        });
        let envelope = encode(&gesture).to_string();
        let op = if raised { "revoke" } else { "restore" };
        assert!(envelope.contains(op), "{envelope}");
        assert!(!envelope.contains("raised"), "{envelope}");
    }
    // Both address fields are required, like every other envelope's.
    assert!(decode(&serde_json::json!({ "op": "revoke", "agent": "c-1" })).is_err());
    assert!(decode(&serde_json::json!({ "op": "restore", "workspace": "/ws" })).is_err());
}
