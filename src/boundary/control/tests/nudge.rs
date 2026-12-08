//! The §8.2 **nudge** (bl-9bef): `litany advance` fired detached — the
//! operator's "run it again from where it stands".

use super::*;
use crate::boundary::dispatch::Deps;

/// The §8.2 nudge (bl-9bef) is one detached `litany advance` row and nothing
/// else. Driven through the chokepoint every seat
/// enters, which is the whole claim the boundary makes.
#[test]
fn a_nudge_launches_the_driver_and_writes_only_that_row() {
    let world = World::new();
    world.repo();
    let mut ui = crate::ui_state::UiState::open(PathBuf::from("/nonexistent/ui.json"));
    let reply = crate::boundary::dispatch::dispatch(
        &world.deps(),
        &mut ui,
        "1000",
        &crate::boundary::Action::Nudge {
            workspace: crate::naming::leaf(&(world.workspace())),
            agent: AGENT.to_owned(),
        },
    );
    assert_eq!(reply, Ok(Reply::Nudged));
    let rows = tail(&world.state(), usize::MAX);
    assert_eq!(rows.len(), 1, "the launch is the whole trail");
    let advance = rows.first().expect("the advance row");
    assert_eq!(advance.argv.get(1).map(String::as_str), Some("advance"));
    assert_eq!(advance.argv.get(3).map(String::as_str), Some(AGENT));
    assert_eq!(advance.exit, DETACHED_EXIT);
}

/// A launch that never happened is a refusal, not a silent success — and the
/// §4.2 trail carries the synthetic-failure row saying so.
#[test]
fn a_nudge_whose_fork_never_landed_refuses_and_leaves_the_row() {
    let world = World::new();
    world.repo();
    let deps = Deps {
        litany: Cli::new("/no/such/litany"),
        ..world.deps()
    };
    let refused = advance(&deps, "1000", &world.workspace(), AGENT);
    assert!(refused.is_err(), "{refused:?}");
    let rows = tail(&world.state(), usize::MAX);
    assert_eq!(rows.len(), 1);
    assert_ne!(rows[0].exit, DETACHED_EXIT, "a fork that never landed");
}
