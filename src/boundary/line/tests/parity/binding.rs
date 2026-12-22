//! The §9.4 model mark's two lines (bl-2ee3): both directions round-trip
//! modulo the seat's context, the set refuses anything but its four words,
//! and the clear refuses a tail.

use super::rt;
use crate::boundary::line::{Context, parse};
use crate::boundary::{Action, Gesture};
use crate::model_pick::{Binding, Effort};

fn gesture(binding: Option<(Option<Effort>, bool)>) -> Gesture {
    Gesture::Act(Action::Binding {
        workspace: "ws".to_owned(),
        agent: "c-1".to_owned(),
        binding: binding.map(|(effort, priority)| Binding {
            provider: "codex".to_owned(),
            model: "gpt-5.4".to_owned(),
            effort,
            priority,
        }),
    })
}

#[test]
fn both_directions_round_trip_and_the_set_says_all_four() {
    rt(gesture(Some((Some(Effort::Low), true))));
    rt(gesture(Some((None, false))));
    rt(gesture(None));
    for line in [
        "/binding",
        "/binding codex gpt-5.4 high",
        "/binding codex gpt-5.4 extreme on",
        "/binding codex gpt-5.4 high maybe",
    ] {
        let err = parse(line, &super::ctx()).expect_err("four words, both vocabularies closed");
        assert!(
            err.contains("usage: /binding <provider> <model> <low|medium|high|off> <on|off>"),
            "{line}: {err}"
        );
    }
    let tail = parse("/clear-binding codex", &super::ctx()).expect_err("a clear takes no words");
    assert!(tail.contains("takes no arguments"), "{tail}");
    let unselected = parse("/binding codex gpt-5.4 off off", &Context::default())
        .expect_err("aimed at a conversation");
    assert!(
        unselected.contains("no workspace in context"),
        "{unselected}"
    );
}
