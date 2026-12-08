//! The **floor** (VISION §4.9's fifth rung, bl-94b4): a per-conversation
//! refusal over a whole descent, and the one pair it does not reach (bl-a821).

use super::*;
use crate::control::policy::Policy;
use crate::opslog::Origin;

/// A `yog-control` ops row.
fn row(words: &[&str]) -> OpEntry {
    OpEntry {
        ts: "TS".to_owned(),
        argv: words.iter().map(|s| (*s).to_owned()).collect(),
        cwd: String::new(),
        exit: 0,
        stdout: String::new(),
        stderr: String::new(),
        origin: Origin::World,
        client: crate::registry::Client::default(),
    }
}

/// One invocation to judge.
fn call(name: &str, agent: &str) -> Request {
    Request {
        id: "t".to_owned(),
        name: name.to_owned(),
        input: serde_json::json!({}),
        role: "worker".to_owned(),
        agent_id: agent.to_owned(),
    }
}

/// What `floors` rules for one invocation, on the shipped table.
fn ruling(floors: &Floors, request: &Request, effect: Effect) -> Ruling {
    floors.ruling(request, effect, &Policy::default())
}

#[test]
fn a_floor_refuses_every_class_above_read_across_the_whole_subtree() {
    let floors = Floors::fold(&[row(&[YOG_CONTROL, "floor", "amber", "raise"])]);
    assert!(floors.floored("amber"));
    assert!(floors.floored("amber-1-2"), "the descent prefix carries it");
    assert!(
        !floors.floored("amberine"),
        "a longer name is another agent"
    );
    assert!(!floors.floored("other"));
    let amber = call("bash", "amber");
    assert_eq!(ruling(&floors, &amber, Effect::Read), Ruling::Pass);
    assert_eq!(ruling(&floors, &amber, Effect::TargetWrite), Ruling::Refuse);
    assert_eq!(
        ruling(&floors, &call("bash", "amber-1"), Effect::Process),
        Ruling::Refuse
    );
    assert_eq!(ruling(&floors, &amber, Effect::Secret), Ruling::Refuse);
    // Outside the descent the table rules alone.
    assert_eq!(
        ruling(&floors, &call("bash", "other"), Effect::TargetWrite),
        Ruling::Pass
    );
}

#[test]
fn the_latest_floor_row_wins_and_every_other_row_reads_as_nothing() {
    let floors = Floors::fold(&[
        row(&[YOG_CONTROL, "floor", "amber", "raise"]),
        row(&[YOG_CONTROL, "floor", "amber", "lower"]),
        // An older trail's answer row, a floor row with a state nobody
        // writes, and another family's row: none of them is a floor.
        row(&[YOG_CONTROL, "answer", "toolu_1", "pass", "call"]),
        row(&[YOG_CONTROL, "floor", "beryl", "sideways"]),
        row(&["yog-monitor", "floor", "beryl", "raise"]),
    ]);
    assert!(!floors.floored("amber"));
    assert!(!floors.floored("beryl"));
    assert_eq!(
        floors,
        Floors::fold(&[row(&[YOG_CONTROL, "floor", "amber", "lower"])])
    );
}

/// **bl-a821**: `revoke` reaches a conversation's descendants and the
/// compactor is one, so a floor over `write_summary` would leave the floored
/// conversation unable to compact.
#[test]
fn a_floor_does_not_reach_the_compactor_s_checkpoint_pair() {
    let floors = Floors::fold(&[row(&[YOG_CONTROL, "floor", "amber", "raise"])]);
    for pair in ["write_summary", "mark_for_deletion"] {
        for agent in ["amber", "amber-1"] {
            assert_eq!(
                ruling(&floors, &call(pair, agent), Effect::TargetWrite),
                Ruling::Pass,
                "{pair} on {agent} is the compaction procedure's own act"
            );
        }
    }
    // The exemption is the pair's and the floor's alone: every other target
    // write under the same floor is refused, and the workspace's own table
    // still rules the pair.
    assert_eq!(
        ruling(&floors, &call("load_skill", "amber"), Effect::TargetWrite),
        Ruling::Refuse
    );
    assert_eq!(
        floors.ruling(
            &call("write_summary", "amber"),
            Effect::TargetWrite,
            &Policy::parse("table:\n  target-write: refuse\n")
        ),
        Ruling::Refuse
    );
}

/// **bl-c6f0**: the url reading is a class, not a pass. A routed fetch tool
/// classifies open-world off its own `url` operand and the shipped table lets
/// it through — and the moment the operator raises the floor over that
/// conversation, the very same call is refused like every other class above
/// read.
#[test]
fn the_url_reading_is_a_class_the_floor_still_bites_on() {
    let fetch = Request {
        input: serde_json::json!({"url": "https://example.invalid/x"}),
        ..call("box2_fetch", "amber")
    };
    let root = crate::control::root::Root {
        writable: vec![std::path::PathBuf::from("/w/agent")],
        cwd: std::path::PathBuf::from("/w/agent"),
        home: std::path::PathBuf::from("/home/op"),
    };
    let effect = classify::classify(&fetch, &root, &Policy::default()).effect;
    assert_eq!(effect, Effect::OpenWorld);
    assert_eq!(ruling(&Floors::fold(&[]), &fetch, effect), Ruling::Pass);
    let floored = Floors::fold(&[row(&[YOG_CONTROL, "floor", "amber", "raise"])]);
    assert_eq!(ruling(&floored, &fetch, effect), Ruling::Refuse);
}
