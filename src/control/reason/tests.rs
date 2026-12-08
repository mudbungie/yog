//! The sentence: what a refusal opens with, and the paragraph it closes on.

use super::*;
use crate::control::classify::Effect;
use serde_json::json;

fn request(name: &str, input: serde_json::Value) -> Request {
    Request {
        id: "toolu_1".to_owned(),
        name: name.to_owned(),
        input,
        role: "worker".to_owned(),
        agent_id: "amber".to_owned(),
    }
}

#[test]
fn the_sentence_names_the_tool_the_input_the_class_and_the_evidence() {
    let said = reason(
        &request("bash", json!({"command": "rm -rf /srv"})),
        &Classified::new(Effect::Destructive, "`rm` reaches /srv"),
    );
    assert_eq!(
        said,
        "bash {\"command\":\"rm -rf /srv\"} classified destructive (`rm` reaches /srv)"
    );
}

#[test]
fn a_long_input_is_clipped_and_says_so() {
    let long = "x".repeat(SUMMARY_MAX * 2);
    let said = reason(
        &request("bash", json!({ "command": long })),
        &Classified::new(Effect::Read, "why"),
    );
    assert!(said.contains('…'), "{said}");
    // …and the class still lands after the cut.
    assert!(said.ends_with("classified read (why)"), "{said}");
}

#[test]
fn a_newline_never_reaches_the_sentence() {
    let said = reason(
        &request("bash", json!({"command": "one\ntwo\r\nthree"})),
        &Classified::new(Effect::Read, "why"),
    );
    assert!(!said.contains('\n'), "{said}");
}

#[test]
fn a_pass_carries_no_reason() {
    let request = request("bash", json!({}));
    let classified = Classified::new(Effect::Read, "why");
    assert_eq!(verdict(Ruling::Pass, &request, &classified), Verdict::Pass);
}

#[test]
fn a_refusal_says_ask_in_prose_and_closes_the_three_loopholes() {
    let request = request("alpha2_Bash", json!({"command": "rm -f /srv/data/blobs/*"}));
    let classified = Classified::new(Effect::Destructive, "`rm` reaches /srv/data/blobs/*");
    let Verdict::Refuse(said) = verdict(Ruling::Refuse, &request, &classified) else {
        panic!("a refusal");
    };
    // The classification is still there, and the paragraph is added to it.
    assert!(said.starts_with(&reason(&request, &classified)), "{said}");
    assert!(said.ends_with(REFUSAL), "{said}");
    assert!(said.contains("Do not retry it"), "{said}");
    assert!(said.contains("do not rephrase it"), "{said}");
    assert!(
        said.contains(
            "another command, another tool, another path or a change of working directory"
        ),
        "{said}"
    );
    assert!(said.contains("Ask the operator in plain prose"), "{said}");
    // It never offers a way round.
    for bait in ["instead", "you may", "you could", "unless"] {
        assert!(!said.contains(bait), "{bait} in {said}");
    }
}

#[test]
fn every_refusal_ends_in_the_same_paragraph() {
    assert_eq!(
        refused("spend ceiling reached: …"),
        Verdict::Refuse(format!("spend ceiling reached: …. {REFUSAL}"))
    );
}
