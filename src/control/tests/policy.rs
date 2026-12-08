//! The per-workspace capability policy, read at the live tip by the real
//! process body, and the bounded input summary the refusal carries.

use super::*;

/// The workspace's own policy, read at the live tip by the shim itself: the
/// same `curl` that passes under the shipped table is refused under a workspace
/// that says so, and the same `python` that passes unmatched is classified by
/// an operator row. Severability, end to end and through the real process
/// body — nothing here is a test seam.
#[test]
fn the_shim_reads_the_workspace_s_own_policy_at_its_live_tip() {
    let w = World::new();
    let env = crate::xdg::Env::from_pairs([
        ("HOME", w.dir.path().join("home").display().to_string()),
        (
            "XDG_STATE_HOME",
            w.dir.path().join("state").display().to_string(),
        ),
    ]);
    let verdict = |w: &World, command: &str| {
        let mut out: Vec<u8> = Vec::new();
        assert_eq!(
            run(
                &mut request("bash", json!({ "command": command })).as_bytes(),
                &mut out,
                &env,
                &w.workspace(),
            ),
            0
        );
        String::from_utf8(out).unwrap()
    };
    // Shipped: an unmatched program and a network reach both pass.
    assert!(verdict(&w, "curl x").contains("pass"));
    assert!(verdict(&w, "python go.py").contains("pass"));
    w.policy(concat!(
        "table:\n",
        "  open-world: refuse\n",
        "rules:\n",
        "  python: destructive\n",
        "secrets:\n",
        "  - .kube\n",
    ));
    // The table override refuses the open-world reach the shipped table let by…
    assert!(verdict(&w, "curl x").contains("refuse"));
    // …the operator's own row classifies what no shipped row named…
    assert!(verdict(&w, "python go.py").contains("refuse"));
    // …and the added secret fragment outranks the program's read row.
    assert!(verdict(&w, "cat .kube/config").contains("refuse"));
}

/// The reason names what the invocation was about to do — bounded, because a
/// model can write a megabyte of `command` and would be handed it back.
#[test]
fn the_reason_carries_a_bounded_input_summary() {
    let w = World::new();
    let closed = Consult {
        policy: Policy::parse("table:\n  open-world: refuse\n"),
        ..w.consult()
    };
    let short = adjudicate(
        &closed,
        &Request::parse(&request("bash", json!({"command": "curl x"}))).unwrap(),
    );
    let Verdict::Refuse(reason) = short else {
        panic!("the override refuses open-world");
    };
    assert!(reason.contains("curl x"), "{reason}");
    assert!(reason.contains("open-world"), "{reason}");

    let long = adjudicate(
        &closed,
        &Request::parse(&request(
            "bash",
            json!({"command": "curl ".to_owned() + &"x".repeat(500) }),
        ))
        .unwrap(),
    );
    let Verdict::Refuse(reason) = long else {
        panic!("the override refuses open-world");
    };
    assert!(reason.contains('…'), "a runaway input is cut: {reason}");
    let sentence = reason.strip_suffix(reason::REFUSAL).expect("the paragraph");
    assert!(
        sentence.len() < 400,
        "and stays readable: {}",
        sentence.len()
    );
}
