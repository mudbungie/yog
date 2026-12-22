//! The verb table's second half (§8.5): the gestures whose subject is a
//! **setting, a standing policy, or a record** — not a conversation or a ball.
//!
//! The cut is where the subject changes, and it is a real seam rather than a
//! line budget's arbitrary point: everything in [`super::ACTIONS`] spends a
//! substrate verb on one conversation or one ball, and everything here writes a
//! policy file, a control row or yog's own trail. `arm` is the first row on
//! this side because arming *is* the mechanism (VISION §4.3/§4.9) — nothing is
//! done to anything when it fires; a setting starts being true.
//!
//! [`table`](crate::boundary::help::table) reads the two as one, so the split
//! is invisible to an operator: no seat ever renders half a roster.

use super::super::{HelpRow, Surface};

/// The standing families and the settings and record verbs, in the order help
/// lists them: the §4.9 monitor's three, the §4.3 loop's two, the §9 config
/// family, the trail's own two, the §6 queue's answer, and the §4.11
/// capability family.
pub const STANDING: &[HelpRow] = &[
    HelpRow {
        verb: "arm",
        usage: "/arm <model>",
        summary: "watch this workspace's agents with a cheap model, and say when work drifts",
        detail: "Turns on the alignment monitor for the focused workspace, pinned to the model you \
                 name. From then on, whenever an agent commits, one small tool-less call reads \
                 its goal and the work since the last check and answers aligned, drifting or \
                 diverged with one sentence — recorded in the command history, which is the only thing \
                 it does by default. The question it asks lives in an editable policy file, \
                 seeded beside the settings the first time you turn it on. Costs money per check; \
                 `/disarm` ends it.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "disarm",
        usage: "/disarm",
        summary: "stop watching this workspace",
        detail: "Removes the focused workspace's monitor setting. No further checks are made and \
                 nothing further is charged; every verdict already recorded stays in the command \
                 history.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "flag",
        usage: "/flag <why…>",
        summary: "raise an attention item on the selected conversation, with a reason",
        detail: "Records that this conversation wants a human look, and why, as its own row in \
                 the command history. It changes nothing else — it does not stop, message or touch the \
                 conversation. It is also the one verb an alignment responder is granted by \
                 default, so that signalling out is a call with a shape rather than a sentence \
                 someone has to read.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "fleet",
        usage: "/fleet <cap>",
        summary: "run the focused project's ready balls here, up to this many at once",
        detail: "Starts a loop on the focused workspace: from then on, whenever it holds fewer \
                 than <cap> balls of the focused project, it claims the top ready one and starts \
                 an agent on it — the same start a ▶ Start click makes, through the same spend \
                 ceiling. It shows as facts beside the balls (how full, how often it looks, when \
                 it last acted) and every start and release is a row in the command history. It never stops \
                 anything that is running. Add a `lease_min` to its entry with `/config cadence` and it \
                 will also release a claim whose conversations have gone quiet for that long, \
                 recording the comparison that decided it. `/disband` ends it.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "disband",
        usage: "/disband",
        summary: "stop starting agents on ready balls in this workspace",
        detail: "Removes the focused workspace's setting for that loop. Nothing further is claimed, \
                 started or released; everything already running is untouched and keeps its \
                 ball. Its own verb rather than a cap of zero, which is a loop still running that \
                 starts nothing and still releases quiet claims.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "config",
        usage: crate::boundary::line::CONFIG_USAGE,
        summary: "read or write a config file: the destination's words, then the text (or nothing)",
        detail: "With text after the destination, writes one configuration file, carrying its \
                 entire new contents. The destination decides how it lands: `brazen` is \
                 validated by bz before it is written, into the seat's own workspace (its \
                 providers, sign-ins and model cache belong to that workspace and nowhere \
                 else), and it holds only what differs from bz's built-in rows: a row named \
                 after a built-in is laid over it field by field, so write the fields you are \
                 changing and no others, because a field restated here outranks the built-in \
                 for good and a later correction to the built-in never reaches this workspace; `models`, `cadence` and a `workflow` are refused if they name a \
                 provider row outside the workspace's routing table (`/providers`); a lineage (`branch` advances one, `fork` \
                 starts one from another, `orphan` starts a fresh one) is committed by \
                 `litany config` on the seat's workspace. The text is everything \
                 after the destination's words, verbatim — whitespace is part of a config file. \
                 With nothing after the destination, reads its current bytes instead — a file \
                 not there yet answers empty text, a lineage answers what its tip holds at that \
                 path, and `/lineages` lists the lineages and the paths to ask for.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "marks",
        usage: "/marks | /marks <branch>",
        summary: "read, or amend, the branch this agent tracks its tasks on",
        detail: "Each agent tracks on a balls branch of its own, in a task space of its own — \
                 so two agents' task churn never collides. With a branch name, points the \
                 focused workspace's space at that branch; `balls/tasks` is the project's \
                 shared task branch, which is the branch an agent is pointed at when it is raised to \
                 work an existing project. Subagents inherit the space they were dispatched \
                 from, so a descent works one set of tasks. The answer is the branch re-read \
                 afterwards, beside the space it is a branch of, never an echo of what was \
                 asked. With no branch, reads the current one instead of changing it.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "model",
        usage: "/model <role> <provider> <model-id>",
        summary: "give a role this model, on the focused workspace's config lineage",
        detail: "Assigns a model to a role for the whole focused workspace: one write, into \
                 providers.yaml on the workspace's default config lineage, through `litany \
                 config`. A provider row outside the workspace's routing table (the rows \
                 `/providers` lists — `/login` or a key in `/config brazen` puts one there), \
                 and a row whose dialect cannot \
                 carry a yog turn, are each refused before anything is written. It reaches the \
                 conversations already running too — a conversation follows its lineage's head \
                 at every step boundary, so this governs the one in front of you at its next \
                 step, and every other one here, and the next one started.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "effort",
        usage: "/effort <role> <low|medium|high|off>",
        summary: "how much reasoning this role's model calls request",
        detail: "Sets the role's effort level in the same providers.yaml assignment `/model` \
                 writes, on the same lineage and through the same `litany config` — so it \
                 reaches every conversation following that lineage at its next step, with \
                 nothing else to press. `off` removes the line, which is the only way to say \
                 no level: absent means none requested and the provider's own default \
                 governs, so there is no third state to write. Whether a given model honors \
                 the level is the wire's fact and is not gated here — a model that declines \
                 it says so in the step's own failure, which is where you will read it. \
                 Refuses a role this workspace's config does not declare, and any word \
                 outside the four.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "priority",
        usage: "/priority <role> <on|off>",
        summary: "ask this role's provider for its priority lane",
        detail: "Turns the priority lane on or off for the role's model calls, in the same \
                 providers.yaml assignment `/model` writes and reaching running conversations \
                 the same way. A checkbox, not a choice of lanes: `off` removes the line, and \
                 off is the provider's own default lane — asking for the standard lane \
                 outright is a different intent that no setting expresses. Whether the \
                 account has a priority lane at all is the wire's fact, caught at the first \
                 call under it rather than here. Not every provider takes the request; the \
                 provider list says which do. Refuses a role this workspace's config does not \
                 declare.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "login",
        usage: "/login <provider> [<pasted code>]",
        summary: "sign this workspace in to a provider row, on the box that holds it",
        detail: "Starts `bz --login` for one provider row **inside the focused workspace's own                  settings**, on the server — so the credential lands where that workspace's                  agents will read it, whichever box you are sitting at. It answers the moment                  the run starts rather than when it finishes: a browser sign-in is minutes of                  your attention and nothing else may wait on it, so what comes back is where                  the run stands, and `/login-tail <provider>` is how you watch the rest.                  Firing it again on a row already signing in cancels that run and starts a                  fresh one — the restart is the cancel, so there is no second verb. yog never                  reads or writes a credential; it carries the flow's lines and nothing else.                  A row that cannot be signed in shows the reason where the verb would be, in                  the provider list. When the run stops with a URL to open instead of finishing — a row with no device code — sign in at that URL in any browser, on any device, and hand what you copied back as `/login <provider> <pasted code>`: it is checked on the box that holds the credential, and only the newest URL can be finished.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "ack",
        usage: "/ack",
        summary: "acknowledge every failure in the command history",
        detail: "Appends the acknowledgement line every failure warning reads past, so a \
                 failure you have understood and chosen to leave alone stops bannering. A new \
                 failure lands after the watermark and banners again.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "seen",
        usage: "/seen",
        summary: "acknowledge the selected conversation and answer the queue that remains",
        detail: "Records what the selected conversation is currently asking about as seen, which \
                 is what takes it off the attention queue — the same watermarks the window writes \
                 simply by having that conversation open, so a headless answer and a windowed one \
                 are the same thing. It is a write, and the answer says so: the receipt names the \
                 conversation it acknowledged, and carries the queue that remains beside it — the \
                 remainder alone reads as a plain `/attention`, since the row it acted on is \
                 exactly the row the remainder no longer holds. It quiets what the \
                 conversation has *said*; undelivered mail is not a watermark and clears only \
                 when a driver reads it. New evidence re-raises it. Refuses when the conversation \
                 is not one yog can see.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "pin",
        usage: "/pin",
        summary: "float this workspace to the front of the strip and keep it there",
        detail: "Adds the selected workspace to the durable pin list every seat orders its \
                 workspace strip by: pinned workspaces come first, in the order they were \
                 pinned, ahead of the rest in name order. A pin is an assertion about the \
                 world, not an arrangement of one screen, so it is the same list on every seat \
                 and it survives a restart. Pinning one already pinned moves it to the end of \
                 the pinned run rather than saying it twice. The answer is the workspace \
                 listing with the ranks it now carries. `/unpin` takes it back out.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "unpin",
        usage: "/unpin",
        summary: "take this workspace back out of the pinned run",
        detail: "Removes the selected workspace from the pin list, so it falls back into name \
                 order with everything unpinned. Says what it means rather than flipping \
                 whatever it found: unpinning one that is not pinned leaves the list alone, \
                 which is what lets two seats send it at once and agree. The answer is the \
                 workspace listing with the ranks it now carries.",
        surface: Surface::Control,
    },
    HelpRow {
        verb: "clear-trail",
        usage: "/clear-trail",
        summary: "empty the command history; the clear is the new history's first row",
        detail: "Starts a fresh `ops.jsonl`. The clear itself is logged as the new history's first \
                 row, so the history never lies about having been cut.",
        surface: Surface::Control,
    },
];
