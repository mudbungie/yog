//! The **capability control** (VISION §4.11, DESIGN §8.6): the executable
//! litany's tool-control seam consults before every granted tool invocation
//! executes, and everything it reads to answer.
//!
//! **The enforcement point already shipped upstream.** Pinned litany carries the
//! seam (its ARCH §3.3 *Tool control*): `workflow.yaml`'s `tool_control:` names
//! one binary, hands it the `tool_use` block plus the calling role and agent id
//! on stdin, and reads one verdict off its stdout, failing closed. The seam
//! reads three words; yog speaks two of them, `pass` and `refuse` (bl-42c7). yog's whole job is to *be* that binary. No new primitive is
//! asked of anyone, and role grants stay exactly as litany ships them: grants
//! are litany's structure, this is yog's policy.
//!
//! Two moves per consult, and nothing else:
//!
//! 1. **Classify** the invocation into the effect vocabulary ([`classify`]) —
//!    invocations, never tool names, because `bash` is every class at once.
//! 2. **Judge** the class by the workspace's table under whatever floor stands
//!    over the conversation ([`judge`]).
//!
//! **Nothing parks** (bl-42c7). A call passes or is refused in band, and the
//! refusal tells the model to ask the operator in prose; there is no approval
//! to wait for, no answer to give and no attended/unattended split.
//!
//! **It writes nothing, ever.** Every fact it needs already has a durable home
//! elsewhere — yog's ops trail, the workspace's policy file, the shipped
//! defaults. And it never calls stop: a stop mid-tool-window wedges the branch
//! permanently (litany's own bl-b98d), so a refusal is an in-band decline the
//! model reads and steps past.
//!
//! **What this is not.** Not confinement. The ambient `PATH` rides beneath the
//! world's prepend, the network is unconfined, and brazen's credentials are
//! shared by deliberate ruling (§16.2). Rule classification bounds accident and
//! drift; adversarial evasion is the OS layer's problem, later and
//! platform-explicit.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::opslog;
use crate::xdg::Env;

pub mod author;
pub mod bash;
pub mod ceiling;
pub mod classify;
pub mod confine;
pub mod judge;
pub mod lex;
pub mod policy;
pub mod reason;
pub mod root;
pub mod rules;
pub mod wire;

use judge::Floors;
use policy::Policy;
use root::Root;
use wire::{Request, Verdict};

/// The multi-call subcommand the `world/tools/` shim re-execs yog under
/// (§8.6). Not a multiplex namespace and not something a human types: litany
/// spawns the control with **no argv at all**, so this word is the whole of its
/// command line. `main.rs` answers it at the process edge beside the other
/// multi-call subcommands, binding the process's real stdin and stdout to
/// [`run`] — the same shape `--editor-apply` and the two world hatches take,
/// and the reason [`run`] takes its streams rather than reaching for them.
pub const SUBCMD: &str = "tool-control";

/// Exit code for a request the control cannot read at all. The seam fails
/// closed on a non-zero exit, which is the right answer to a broken protocol:
/// an invocation nobody could adjudicate must not execute.
const UNREADABLE: i32 = 2;

/// Everything one consult reads, resolved. Owned so the judgment is a pure
/// function of it — the seam of every test below.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Consult {
    /// The workspace root — the control's own cwd, per litany's contract.
    pub workspace: PathBuf,
    /// The composed world, from which balls' own layout is folded **per
    /// project** — where the bl-delivery formula is rooted, and where the §4.10
    /// attempt formula places a fan candidate's worktree. balls' value, not a
    /// mirror of it (§16.7 W8), so both formulas are asked of the crate that
    /// owns them; the world rather than one layout since bl-262a, because the
    /// store — and therefore the territory — a project's worktrees live in is a
    /// fact of that project's directory (§16.2's one-store-per-project
    /// invariant), and a claim in an operator's own checkout cuts its worktree
    /// in the operator's own bundle.
    pub world: crate::xdg::Env,
    /// yog's state root, holding the `ops.jsonl` this fold reads.
    pub state_root: PathBuf,
    /// `$HOME`, for `~` in operands.
    pub home: PathBuf,
    /// The agent's working directory as litany's own mark reports it; `None`
    /// for an agent that never moved, whose tools run in its worktree.
    pub cwd: Option<PathBuf>,
    /// The workspace's standing policy at its **live** config tip — the
    /// operator's overrides of the shipped table, ruleset and secret list.
    /// Default is the shipped state, so a workspace that declares nothing is
    /// adjudicated exactly as one that has never been edited (§8.6
    /// severability).
    pub policy: Policy,
    /// The §3.5 spend ceiling's sentence for this world, or `None` when the
    /// world is unbounded, unpriced, or still under the number (§8.6's last
    /// bullet, bl-4b48). A value rather than a question, because answering it
    /// is a `steps/` walk of every workspace and the judgment below must ask it
    /// **once per consult** — see [`ceiling::reached`].
    pub ceiling: Option<String>,
}

impl Consult {
    /// Resolve a consult from the composed world env and the workspace litany
    /// named. Two of its three disk reads are the caller's — the cwd mark and
    /// the policy file — and the third is [`ceiling::reached`], resolved here
    /// because *once per consult* is what §8.6's last bullet asks of it and
    /// this is the one place a consult is made.
    pub fn new(env: &Env, workspace: &Path, cwd: Option<PathBuf>, policy: Policy) -> Consult {
        Consult {
            workspace: workspace.to_path_buf(),
            world: env.clone(),
            state_root: env.yog_state_root(),
            home: env.home_dir(),
            cwd,
            policy,
            ceiling: ceiling::reached(env),
        }
    }

    /// The writable root and cwd for `agent_id`, over the trail's claim rows.
    fn root(&self, agent_id: &str, entries: &[opslog::OpEntry]) -> Root {
        let agent = root::agent_worktree(&self.workspace, agent_id);
        let claimant = self
            .workspace
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut writable = vec![agent.clone()];
        writable.extend(root::bound_worktrees(entries, &self.world, &claimant));
        // …and the §4.10 fan's candidates beside it: with N > 1 the work does
        // not happen in `work/<id>` at all, it happens in each candidate's own
        // attempt worktree, so a root that named only the claim would refuse
        // every write a fanned drone makes. Derived from the same trail and the
        // same claim — yog's own rows, never the agent's mark (`root`).
        writable.extend(root::candidate_worktrees(
            entries,
            &self.world,
            &self.workspace,
            &claimant,
        ));
        Root {
            cwd: self.cwd.clone().unwrap_or(agent),
            writable,
            home: self.home.clone(),
        }
    }
}

/// Adjudicate one invocation: classify it, then judge the class against the
/// workspace's table under any floor that stands. Pure over `consult` plus one
/// read of the ops trail.
pub fn adjudicate(consult: &Consult, request: &Request) -> Verdict {
    let entries = opslog::tail(&consult.state_root, usize::MAX);
    // §3.5's ceiling sits ahead of the table, the floor and the class this
    // invocation would have landed in: it refuses **every** class over every
    // conversation in the world, so nothing below it needs to be asked.
    if let Some(sentence) = &consult.ceiling {
        return reason::refused(sentence);
    }
    let root = consult.root(&request.agent_id, &entries);
    let classified = classify::classify(request, &root, &consult.policy);
    let ruling = Floors::fold(&entries).ruling(request, classified.effect, &consult.policy);
    reason::verdict(ruling, request, &classified)
}

/// The `world/tools/` shim's process body: read one request, answer one verdict.
/// Exit 0 on any answer — including a refusal, which is an answer — and
/// [`UNREADABLE`] only when the request itself could not be read, which the seam
/// then fails closed on.
pub fn run(stdin: &mut dyn Read, stdout: &mut dyn Write, env: &Env, workspace: &Path) -> i32 {
    let mut raw = String::new();
    if stdin.read_to_string(&mut raw).is_err() {
        return UNREADABLE;
    }
    let Some(request) = Request::parse(&raw) else {
        return UNREADABLE;
    };
    let cwd = root::agent_cwd(workspace, &request.agent_id);
    // The policy is read **here**, per consult, off the config lineage's live
    // tip: the control acts for the operator, so a revocation written a second
    // ago binds on the very next invocation (§8.6).
    let policy = Policy::read(workspace);
    let verdict = adjudicate(&Consult::new(env, workspace, cwd, policy), &request);
    if writeln!(stdout, "{}", verdict.json()).is_err() {
        return UNREADABLE;
    }
    0
}

/// The workspace the control was consulted about: litany's own env var, else the
/// process cwd — which litany also sets to the workspace root, so the fallback
/// is the same fact by its other spelling.
pub fn workspace_of(env: &Env) -> PathBuf {
    env.litany_conv_repo()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
}

#[cfg(test)]
mod tests;
