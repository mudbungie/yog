//! `litany model <ws> <agent> <provider> <model> [--effort <level>]
//! [--priority] | --clear` — the §9.4 **model mark** (REMOTE §9.29, bl-2ee3;
//! litany ARCH §4.3, upstream bl-246f), its own file beside the table for the
//! reason [`workflow`](super::workflow) has one: one verb, one argv, one
//! origin.
//!
//! Piped, not detached, on the workflow mark's terms exactly: litany's
//! refusals — an agent the workspace has not got, a role its followed config
//! declares no entry for — come back in litany's own words, and every one of
//! them precedes the write. The verb's product on stdout is nothing; the
//! confirmation rides stderr, which the captured [`Outcome`] carries whole.
//!
//! **Bare would be a read**, and yog never spells it — the workflow verb's
//! rule again. `litany model <ws> <agent>` answers one prose line, and the
//! same fact rides `reply/governing` as `binding`, derived by yog over the
//! same ref (`config_edit::branch::model_mark`). So this always names its
//! direction: `Some` is the pair and its knobs, `None` is `--clear`.

use std::io;
use std::path::Path;

use super::{Bound, Outcome, run_logged};
use crate::model_pick::Binding;
use crate::opslog::Origin;

/// The litany subcommand (pinned to `src/bin/litany.rs`, §8.2).
const MODEL: &str = "model";

/// Write the mark as `binding` states it, or clear it (`None`).
pub fn model(
    litany: &Bound,
    state_root: &Path,
    ts: &str,
    agent: &str,
    binding: Option<&Binding>,
) -> io::Result<Outcome> {
    let ws_s = litany.workspace_arg();
    let tail = binding.map_or_else(|| vec!["--clear".to_owned()], Binding::argv);
    let mut args = vec![MODEL, &ws_s, agent];
    args.extend(tail.iter().map(String::as_str));
    run_logged(
        litany.cli(),
        state_root,
        ts,
        litany.workspace(),
        &args,
        Origin::Conversation,
    )
}
