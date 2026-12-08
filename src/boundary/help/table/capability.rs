//! The **capability family's** pages (VISION §4.11): the §4.9 fifth rung's two
//! directions. Split off
//! [`standing`](super::standing) at §12's budget, and joined back beside it —
//! no split here is a seam an operator can see.

use super::{HelpRow, Surface};

/// `/revoke` and `/restore`.
pub const CAPABILITY: &[HelpRow] = &[
    HelpRow {
        verb: "revoke",
        usage: "/revoke",
        summary: "refuse everything but a read on this conversation, and its descendants",
        detail: "Stops letting the selected conversation act: from its next tool call, \
                 everything but a read is refused in band, and the model is told to ask you in \
                 prose rather than rephrase the call. **A read is what the call does, not which \
                 tool it is**: every invocation is classified on what it reaches, so `bash` \
                 running `ls`, `cat` or `echo` is a read and still runs, while the same \
                 `bash` writing outside its worktree, reaching the network or touching \
                 credentials is refused. It keeps its branch and keeps reading, so nothing is \
                 lost and nothing is killed. It covers the conversation and everything below \
                 it, including children it has not spawned yet. Nothing waits for an approval: \
                 there is no call to release, and `/restore` is the way to let it act again.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "restore",
        usage: "/restore",
        summary: "let this conversation act again",
        detail: "Lifts a floor `/revoke` put on the selected conversation: its calls are \
                 adjudicated by the ordinary policy again, from its next one. It drives \
                 nothing — prompt or nudge the conversation to have it carry on. If \
                 an ancestor is still revoked, the conversation stays floored under it, and the \
                 reply says so rather than claiming a restore it did not make.",
        surface: Surface::Control,
    },
];
