//! The **policy** families' half of the parity table (§8.5): the gestures whose
//! subject is what an agent may do rather than what it is doing — the §4.9
//! floor, the §4.9 monitor, and the §4.3 armed loop.
//!
//! Split from [`super`] at §12's cap, on the seam those three share: each is
//! aimed by the seat, each carries only what no seat could supply, and each
//! reads back as itself from the seat it was spelled at.

use super::super::ctx;
use super::rt;
use crate::boundary::line::{Context, parse};
use crate::boundary::{Action, Gesture, Query};
use crate::monitor::Verb;

/// bl-42c7: no call parks, so `/answer` is no verb — the line refuses it as it
/// refuses any word it does not know.
#[test]
fn the_retired_answer_verb_is_refused() {
    let gone = parse("/answer pass", &ctx()).expect_err("nothing is held to answer");
    assert!(gone.contains("answer"), "{gone}");
}

/// The §4.9 fifth rung: two verbs, aimed by the seat, each
/// carrying nothing at all — the direction *is* the verb.
#[test]
fn the_capability_floor_round_trips_both_ways_and_takes_no_words() {
    for raised in [true, false] {
        rt(Gesture::Act(Action::Floor {
            workspace: "ws".to_owned(),
            agent: "c-1".to_owned(),
            raised,
        }));
    }
    let extra = parse("/revoke everything", &ctx()).expect_err("it takes no arguments");
    assert!(extra.contains("takes no arguments"), "{extra}");
    let unaimed = parse("/restore", &Context::default()).expect_err("nothing is selected");
    assert!(unaimed.contains("no workspace in context"), "{unaimed}");
    let unselected = parse(
        "/restore",
        &Context {
            workspace: Some("ws".to_owned()),
            ..Context::default()
        },
    )
    .expect_err("a floor is written for a conversation, and none is selected");
    assert!(
        unselected.contains("no conversation is selected"),
        "{unselected}"
    );
}

/// The alignment monitor's three (VISION §4.9): arming carries its model pin,
/// disarming names nothing, and a flag carries its reason verbatim.
#[test]
fn every_monitor_action_round_trips() {
    rt(Gesture::Act(Action::Monitor(Verb::Arm {
        workspace: "ws".to_owned(),
        model: "claude-haiku-4-5".to_owned(),
    })));
    rt(Gesture::Act(Action::Monitor(Verb::Disarm {
        workspace: "ws".to_owned(),
    })));
    rt(Gesture::Act(Action::Monitor(Verb::Flag {
        workspace: "ws".to_owned(),
        agent: "c-1".to_owned(),
        reason: "it is rewriting an unrelated crate".to_owned(),
    })));
    rt(Gesture::Ask(Query::Workspaces));
}

/// The armed loop's two (VISION §4.3): arming carries its cap, disbanding names
/// nothing at all. The project and the workspace are the seat's, so the line
/// elides them and the context supplies them back.
#[test]
fn every_fleet_action_round_trips() {
    rt(Gesture::Act(Action::Fleet(crate::fleet::Verb::Arm {
        workspace: "ws".to_owned(),
        project: "proj".to_owned(),
        cap: 4,
    })));
    rt(Gesture::Act(Action::Fleet(crate::fleet::Verb::Disarm {
        workspace: "ws".to_owned(),
    })));
    rt(Gesture::Ask(Query::Conversations {
        workspace: "ws".to_owned(),
    }));
    rt(Gesture::Ask(Query::Balls));
    rt(Gesture::Ask(Query::Board));
    rt(Gesture::Ask(Query::Attention));
    rt(Gesture::Ask(Query::Ops { max: 12 }));
    // Both moods of the needle: text, and the empty one that clears.
    for text in ["", "tekeli-li"] {
        rt(Gesture::Ask(Query::Search {
            text: text.to_owned(),
        }));
    }
    // Both moods of the work-diff: the listing, and one file's patch.
    for file in [
        None,
        Some(crate::workdiff::WorkFile {
            ball: "bl-1".to_owned(),
            handle: None,
            path: "src/a.rs".to_owned(),
        }),
        // The three-word form: a fan candidate's file (bl-c2bd).
        Some(crate::workdiff::WorkFile {
            ball: "bl-1".to_owned(),
            handle: Some("at-1a2b3c4d".to_owned()),
            path: "src/a.rs".to_owned(),
        }),
    ] {
        rt(Gesture::Ask(Query::WorkDiff {
            workspace: "ws".to_owned(),
            file,
        }));
    }
    // The §3.9 projection: the address is the seat's and it takes nothing else.
    rt(Gesture::Ask(Query::Science {
        workspace: "ws".to_owned(),
    }));
    rt(Gesture::Ask(Query::Help { verb: None }));
    rt(Gesture::Ask(Query::Help {
        verb: Some("prepare".to_owned()),
    }));
}

/// The §3.5 spend family (bl-53d1): every word stated, nothing elided, so
/// each act round-trips from a seat holding nothing at all — and the figures
/// come back to the micro, `off` spelling both deletes.
#[test]
fn every_spend_gesture_round_trips_from_an_empty_seat() {
    use crate::spend::Price;
    let bare = Context::default();
    let gestures = [
        Gesture::Act(Action::Price {
            provider: "anthropic".to_owned(),
            model: "opus".to_owned(),
            rates: Some(Price {
                input: 15_000_000,
                output: 75_000_000,
                cache_read: 1_500_000,
                cache_write: 18_750_000,
            }),
        }),
        Gesture::Act(Action::Price {
            provider: "claude-session-direct".to_owned(),
            model: crate::spend::ANY.to_owned(),
            rates: Some(Price::default()),
        }),
        Gesture::Act(Action::Price {
            provider: "anthropic".to_owned(),
            model: "opus".to_owned(),
            rates: None,
        }),
        Gesture::Act(Action::Ceiling {
            micro_usd: Some(12_500_000),
        }),
        Gesture::Act(Action::Ceiling { micro_usd: None }),
        Gesture::Ask(Query::Prices),
    ];
    for gesture in gestures {
        rt(gesture.clone());
        let line = crate::boundary::line::spell(&gesture);
        assert_eq!(parse(&line, &bare), Ok(gesture), "via {line} at no seat");
    }
    // Two rates price a row, the other two being the table's own zeros; three
    // is the cache-read alone.
    assert_eq!(
        parse("/price anthropic opus 15 75", &bare),
        Ok(Gesture::Act(Action::Price {
            provider: "anthropic".to_owned(),
            model: "opus".to_owned(),
            rates: Some(Price {
                input: 15_000_000,
                output: 75_000_000,
                cache_read: 0,
                cache_write: 0,
            }),
        }))
    );
    assert_eq!(
        parse("/price anthropic opus 15 75 1.5", &bare),
        Ok(Gesture::Act(Action::Price {
            provider: "anthropic".to_owned(),
            model: "opus".to_owned(),
            rates: Some(Price {
                input: 15_000_000,
                output: 75_000_000,
                cache_read: 1_500_000,
                cache_write: 0,
            }),
        }))
    );
}
