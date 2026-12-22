//! **One conversation's own binding through the chokepoint** (bl-2ee3),
//! against a recorder `litany`: what reaches the substrate is the
//! workspace-bound `litany model <ws> <agent> …` or `--clear`, the pick's
//! provider gates stand ahead of the set, and nothing is committed to a
//! lineage either way.

use super::knobs::workspace;
use super::{ACME, deps_at, fire, script, seed_wall};
use crate::boundary::Action;
use crate::boundary::dispatch::Deps;
use crate::boundary::reply::Reply;
use crate::git_tree::tests::fixture::Fixture;
use crate::model_pick::{Binding, Effort};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::{TempDir, tempdir};

const AGENT: &str = "20260101T000000Z-r1";

/// A world whose `litany` appends each argv to a log, one line per run.
fn recorded(fx: &Fixture) -> (Deps, PathBuf, (TempDir, TempDir)) {
    let (root, bin) = (tempdir().unwrap(), tempdir().unwrap());
    let log = bin.path().join("log");
    let litany = script(
        bin.path(),
        "litany",
        &format!("echo \"$*\" >> {}\nexit 0\n", log.display()),
    );
    let deps = super::seeing(
        &deps_at(root.path(), &litany, Path::new("/no/bl")),
        &[fx.path.as_path()],
    );
    seed_wall(&deps, &fx.path, ACME);
    (deps, log, (root, bin))
}

fn bind(fx: &Fixture, binding: Option<Binding>) -> Action {
    Action::Binding {
        workspace: crate::naming::leaf(&fx.path),
        agent: AGENT.to_owned(),
        binding,
    }
}

fn on(provider: &str, model: &str, effort: Option<Effort>, priority: bool) -> Binding {
    Binding {
        provider: provider.to_owned(),
        model: model.to_owned(),
        effort,
        priority,
    }
}

#[test]
fn the_set_and_the_clear_each_spawn_the_bound_litany_verb() {
    let fx = workspace();
    let (deps, log, _held) = recorded(&fx);
    let ws = fx.path.display().to_string();
    for (binding, tail) in [
        (
            Some(on("acme", "m-9", Some(Effort::Medium), true)),
            "acme m-9 --effort medium --priority",
        ),
        (Some(on("acme", "m-9", None, false)), "acme m-9"),
        (None, "--clear"),
    ] {
        let reply = fire(&deps, &bind(&fx, binding));
        assert!(
            matches!(&reply, Ok(Reply::Outcome(o)) if o.ok()),
            "{reply:?}"
        );
        let ran = fs::read_to_string(&log).unwrap();
        assert_eq!(
            ran.lines().last(),
            Some(format!("model {ws} {AGENT} {tail}").as_str())
        );
    }
}

/// The pick's gates, in the pick's words: a row the workspace does not have
/// and an id that is not a plain word each refuse before litany is run.
#[test]
fn a_dead_row_and_an_unwritable_id_refuse_before_anything_runs() {
    let fx = workspace();
    let (deps, log, _held) = recorded(&fx);
    let dead = fire(&deps, &bind(&fx, Some(on("nowhere", "m-9", None, false)))).unwrap_err();
    assert!(dead.contains("no provider row `nowhere`"), "{dead}");
    let odd = fire(&deps, &bind(&fx, Some(on("acme", "--clear", None, false)))).unwrap_err();
    assert!(
        odd.contains("cannot be written as a plain model id"),
        "{odd}"
    );
    assert!(!log.exists(), "nothing ran");
}
