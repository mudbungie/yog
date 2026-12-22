//! The §9.4 model mark's envelopes (bl-2ee3): both directions on the wire,
//! and the strictness the set's four fields are read under.

use crate::boundary::codec::{decode, encode};
use crate::boundary::{Action, Gesture};
use crate::model_pick::{Binding, Effort};
use serde_json::json;

/// One entry per direction and one per spelling of the level: a level, and
/// the `null` that asks for none.
pub(super) fn surface() -> Vec<Gesture> {
    vec![
        gesture(Some(binding(Some(Effort::High), true))),
        gesture(Some(binding(None, false))),
        gesture(None),
    ]
}

fn binding(effort: Option<Effort>, priority: bool) -> Binding {
    Binding {
        provider: "codex".to_owned(),
        model: "gpt-5.4".to_owned(),
        effort,
        priority,
    }
}

fn gesture(binding: Option<Binding>) -> Gesture {
    Gesture::Act(Action::Binding {
        workspace: "ws".into(),
        agent: "c-1".into(),
        binding,
    })
}

#[test]
fn the_set_states_all_four_and_the_clear_is_its_own_op() {
    assert_eq!(
        encode(&gesture(Some(binding(Some(Effort::High), true)))),
        json!({ "op": "binding", "workspace": "ws", "agent": "c-1", "provider": "codex",
                "model": "gpt-5.4", "effort": "high", "priority": true })
    );
    assert_eq!(
        encode(&gesture(Some(binding(None, false)))),
        json!({ "op": "binding", "workspace": "ws", "agent": "c-1", "provider": "codex",
                "model": "gpt-5.4", "effort": null, "priority": false })
    );
    assert_eq!(
        encode(&gesture(None)),
        json!({ "op": "clear-binding", "workspace": "ws", "agent": "c-1" })
    );
    for g in surface() {
        assert_eq!(decode(&encode(&g)), Ok(g));
    }
}

/// A set that left a knob out is refused by name rather than read as *off*:
/// the binding is whole, so a missing field is a seat that forgot one.
#[test]
fn a_set_missing_a_field_or_naming_an_unknown_level_refuses() {
    let whole = json!({ "op": "binding", "workspace": "ws", "agent": "c-1", "provider": "codex",
                        "model": "gpt-5.4", "effort": null, "priority": false });
    for field in ["provider", "model", "effort", "priority"] {
        let mut o = whole.clone();
        o.as_object_mut().unwrap().remove(field);
        let err = decode(&o).expect_err("every field is stated");
        assert!(err.contains(field), "{field}: {err}");
    }
    let mut o = whole;
    o["effort"] = json!("extreme");
    let err = decode(&o).expect_err("the vocabulary is closed");
    assert!(err.contains("low|medium|high|off or null"), "{err}");
}
