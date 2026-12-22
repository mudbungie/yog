//! The §9.4 model-mark read (bl-2ee3) over real-git workspaces: the mark
//! answers whole, the role's entry answers when none stands, and every way a
//! binding cannot be stated is the absence it is.

use super::{RoleBinding, read};
use crate::model_pick::RoleModel;
use crate::test_support::workspace::{seed_agent_branch, seed_workspace_config};
use std::path::Path;
use tempfile::TempDir;

const PROVIDERS: &str = "roles:\n  worker:\n    provider: anthropic\n    model: opus\n    \
     effort: high\n    priority: true\n  reviewer:\n    provider: codex\n    model: mini\n";

fn workspace() -> TempDir {
    let dir = TempDir::new().expect("tmp");
    seed_workspace_config(dir.path(), &[("providers.yaml", PROVIDERS)]);
    dir
}

/// Write `refs/litany/model/<agent>` at a blob of `body`, as litany's verb
/// does: the ref names the blob itself.
fn mark(ws: &Path, agent: &str, body: &str) {
    let staged = ws.join("mark.tmp");
    std::fs::write(&staged, body).unwrap();
    let repo = ws.join("repo.git");
    let hashed = crate::git_env::output(
        crate::git_env::git()
            .arg("--git-dir")
            .arg(&repo)
            .args(["hash-object", "-w", "--"])
            .arg(&staged),
    )
    .unwrap();
    let oid = String::from_utf8_lossy(&hashed.stdout).trim().to_owned();
    let status = crate::git_env::status(crate::git_env::git().arg("--git-dir").arg(&repo).args([
        "update-ref",
        &format!("refs/litany/model/{agent}"),
        &oid,
    ]))
    .unwrap();
    assert!(status.success());
}

fn row(role: &str, provider: &str, model: &str, effort: Option<&str>, priority: bool) -> RoleModel {
    RoleModel {
        role: role.to_owned(),
        provider: provider.to_owned(),
        model: model.to_owned(),
        effort: effort.map(str::to_owned),
        priority,
    }
}

#[test]
fn an_unmarked_conversation_runs_its_roles_entry_on_the_config_it_follows() {
    let ws = workspace();
    seed_agent_branch(ws.path(), "amber", None);
    seed_agent_branch(ws.path(), "amber-1", Some("reviewer"));
    assert_eq!(
        read(ws.path(), "amber", "config/default").unwrap(),
        Some(RoleBinding {
            row: row("worker", "anthropic", "opus", Some("high"), true),
            marked: false,
        })
    );
    assert_eq!(
        read(ws.path(), "amber-1", "config/default").unwrap(),
        Some(RoleBinding {
            row: row("reviewer", "codex", "mini", None, false),
            marked: false,
        })
    );
}

/// The mark replaces all four: the role asks `high` on the priority lane, the
/// mark names neither, and the answer is neither — never the lineage's.
#[test]
fn a_mark_answers_whole_and_for_that_conversation_alone() {
    let ws = workspace();
    seed_agent_branch(ws.path(), "amber", None);
    seed_agent_branch(ws.path(), "birch", None);
    mark(ws.path(), "amber", "provider: codex\nmodel: gpt-5.4\n");
    assert_eq!(
        read(ws.path(), "amber", "config/default").unwrap(),
        Some(RoleBinding {
            row: row("worker", "codex", "gpt-5.4", None, false),
            marked: true,
        })
    );
    let other = read(ws.path(), "birch", "config/default").unwrap().unwrap();
    assert_eq!(
        (other.row.provider.as_str(), other.marked),
        ("anthropic", false)
    );
}

/// The serializer quotes a string that would read as another type, and an id
/// may hold a colon: each is read back as the string it is.
#[test]
fn the_knobs_and_the_quoting_litany_writes_are_read_back() {
    let ws = workspace();
    seed_agent_branch(ws.path(), "amber", None);
    mark(
        ws.path(),
        "amber",
        "provider: 'it''s'\nmodel: \"5\"\neffort: low\npriority: true\n",
    );
    let found = read(ws.path(), "amber", "config/default").unwrap().unwrap();
    assert_eq!(found.row, row("worker", "it's", "5", Some("low"), true));
    mark(
        ws.path(),
        "amber",
        "provider: ollama\nmodel: qwen2.5:7b\npriority: false\n",
    );
    let found = read(ws.path(), "amber", "config/default").unwrap().unwrap();
    assert_eq!(
        found.row,
        row("worker", "ollama", "qwen2.5:7b", None, false)
    );
}

/// A blob without the pair is not a binding: the role's entry is answered.
#[test]
fn a_mark_that_does_not_carry_the_pair_reads_as_no_mark() {
    let ws = workspace();
    seed_agent_branch(ws.path(), "amber", None);
    mark(ws.path(), "amber", "provider: codex\n");
    let found = read(ws.path(), "amber", "config/default").unwrap().unwrap();
    assert_eq!((found.row.model.as_str(), found.marked), ("opus", false));
}

/// A role the config does not declare, and a config that cannot be read, are
/// one absence.
#[test]
fn an_undeclared_role_and_an_unreadable_config_answer_none() {
    let ws = workspace();
    seed_agent_branch(ws.path(), "amber-2", Some("critic"));
    assert_eq!(read(ws.path(), "amber-2", "config/default").unwrap(), None);
    seed_agent_branch(ws.path(), "amber", None);
    assert_eq!(read(ws.path(), "amber", "no-such-commit").unwrap(), None);
}
