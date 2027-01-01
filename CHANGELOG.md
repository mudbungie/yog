# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.121](https://github.com/mudbungie/yog/compare/v0.0.120...v0.0.121) - 2027-01-01

### Changes

- refuse P-256 — the provider verifies ML-DSA-87 and nothing else (HOLD: deliver only after REMOTE 15.5 steps 1-5) [bl-edb8]

## [0.0.120](https://github.com/mudbungie/yog/compare/v0.0.119...v0.0.120) - 2027-01-01

### Changes

- the pins step to litany =0.0.24, brazen =0.0.27, ingested from the registry

## [0.0.119](https://github.com/mudbungie/yog/compare/v0.0.118...v0.0.119) - 2026-12-31

### Changes

- the reconciler reads only the first hundred image tags, so a box stops upgrading at the hundredth release [bl-9ebe]
- the mint founds ML-DSA-87 and the registration door signs for it; P-256 clients keep working [bl-895e]

## [0.0.118](https://github.com/mudbungie/yog/compare/v0.0.117...v0.0.118) - 2026-12-21

### Changes

- The conversations reply says how many agents under a row are running now [bl-b85c]
- Text the server sends for people to read says agents, balls and command history, not the code's metaphors [bl-53a8]

## [0.0.117](https://github.com/mudbungie/yog/compare/v0.0.116...v0.0.117) - 2026-12-21

### Changes

- Provider, model, effort and priority are per workspace role on the wire: give one conversation its own binding [bl-2ee3]

## [0.0.116](https://github.com/mudbungie/yog/compare/v0.0.115...v0.0.116) - 2026-12-21

### Changes

- The reconcile timers never fire on a box whose user logs in later than their boot delay [bl-b030]

## [0.0.115](https://github.com/mudbungie/yog/compare/v0.0.114...v0.0.115) - 2026-12-09

### Changes

- the lockfile moves past the day's advisories: serde,serde_core,serde_derive
- No tool call parks for the operator: the hold verdict, the answer verb and the held row are deleted; a class the table does not pass is refused in band [bl-42c7]

## [0.0.114](https://github.com/mudbungie/yog/compare/v0.0.113...v0.0.114) - 2026-12-07

### Changes

- update Cargo.lock dependencies

## [0.0.113](https://github.com/mudbungie/yog/compare/v0.0.112...v0.0.113) - 2026-12-04

### Changes

- A step that failed every attempt in band is a wound: the transcript says why the conversation stopped (HollowPliers: DNS failure, transcript silent) [bl-6816]

## [0.0.112](https://github.com/mudbungie/yog/compare/v0.0.111...v0.0.112) - 2026-12-03

### Changes

- macOS suite: two 'unbindable address' tests assume port 1 is privileged — macOS binds it [bl-b8ef]

## [0.0.111](https://github.com/mudbungie/yog/compare/v0.0.110...v0.0.111) - 2026-12-03

### Changes

- brazen =0.0.26 + litany =0.0.23: yog's outbound LLM HTTPS offers X25519MLKEM768 first — the embedded adapter leaves rustls' ring provider for aws-lc-rs, and the docs that say two providers are on stop saying it [bl-8cf2]

## [0.0.110](https://github.com/mudbungie/yog/compare/v0.0.109...v0.0.110) - 2026-12-03

### Changes

- Post-quantum key exchange on the wire: rustls provider ring -> aws-lc-rs (X25519MLKEM768), lift the aws-lc-sys ban [bl-75ca]

## [0.0.109](https://github.com/mudbungie/yog/compare/v0.0.108...v0.0.109) - 2026-11-24

### Changes

- REMOTE 5.8 in force: a host that sends holding on its invocations read is pushed every job over one open read, with a heartbeat; old hosts unchanged [bl-f5cd]

## [0.0.108](https://github.com/mudbungie/yog/compare/v0.0.107...v0.0.108) - 2026-11-22

### Changes

- the pins step to litany =0.0.22, brazen =0.0.25, ingested from the registry

## [0.0.107](https://github.com/mudbungie/yog/compare/v0.0.106...v0.0.107) - 2026-11-21

### Changes

- nothing is refused because a machine is busy: a read aimed at a working machine queues one ask behind its job, and a machine heard from a moment ago is there [bl-d9ad]

## [0.0.106](https://github.com/mudbungie/yog/compare/v0.0.105...v0.0.106) - 2026-11-21

### Changes

- a machine mid-job vanishes from provider listings and refuses named reads: busy is told from asleep by the job the mailbox holds, and a busy machine answers from its last known rows [bl-3b4b]

## [0.0.105](https://github.com/mudbungie/yog/compare/v0.0.104...v0.0.105) - 2026-11-21

### Changes

- the pins step to litany =0.0.21, brazen =0.0.24, ingested from the registry

## [0.0.104](https://github.com/mudbungie/yog/compare/v0.0.103...v0.0.104) - 2026-11-20

### Changes

- Any seat finishes any sign-in: one bare command line per row, the authorize URL crosses as the lane's authorize key, and the pasted code goes back as login's code (edition 31) [bl-0127]
- A workspace's brazen config carries its own copy of the built-in provider rows, so a corrected built-in never reaches an existing workspace [bl-b1ea]

## [0.0.103](https://github.com/mudbungie/yog/compare/v0.0.102...v0.0.103) - 2026-11-20

### Changes

- The router's wait for a routed tool counts polls, so its two minutes run about three [bl-cb6d]
- Container server cannot see a sibling tool's sign-in: an ambient-credential row reads 'not signed in' under the container unit [bl-0da0]

## [0.0.102](https://github.com/mudbungie/yog/compare/v0.0.101...v0.0.102) - 2026-11-20

### Changes

- A provider row names its machine as a field, so a seat never splits the qualified name to learn it [bl-471d]

## [0.0.101](https://github.com/mudbungie/yog/compare/v0.0.100...v0.0.101) - 2026-11-19

### Changes

- the pins step to litany =0.0.20, brazen =0.0.23, ingested from the registry
- A restarted foot serves at once: an advertisement supersedes the read its certificate holds [bl-96e0]

## [0.0.100](https://github.com/mudbungie/yog/compare/v0.0.99...v0.0.100) - 2026-11-19

### Changes

- update Cargo.lock dependencies

## [0.0.99](https://github.com/mudbungie/yog/compare/v0.0.98...v0.0.99) - 2026-11-18

### Changes

- the pins step to litany =0.0.19, brazen =0.0.23, ingested from the registry

## [0.0.98](https://github.com/mudbungie/yog/compare/v0.0.97...v0.0.98) - 2026-11-18

### Changes

- Driven proof on two machines: a message from a seat, the model call on one registered foot, the tool call on another [bl-faf3]

## [0.0.97](https://github.com/mudbungie/yog/compare/v0.0.96...v0.0.97) - 2026-11-18

### Changes

- bz arm: a role whose provider is <row>@<client> makes its model call as an invocation on that machine [bl-e0c9]

## [0.0.96](https://github.com/mudbungie/yog/compare/v0.0.95...v0.0.96) - 2026-11-18

### Changes

- the pins step to litany =0.0.18, brazen =0.0.22, ingested from the registry
- a red unattended run reaches the operator once per streak: scripts/alarm.sh opens one issue per scheduled workflow on the first red run and the next green run closes it; and the landing refuses without the release token instead of dispatching a workflow that cannot release [bl-3102]

## [0.0.95](https://github.com/mudbungie/yog/compare/v0.0.94...v0.0.95) - 2026-11-18

### Changes

- a capture is N posts (complete.partial, capture.since, reply/routed.partial), and a run lives while its asker listens [bl-d414]

## [0.0.94](https://github.com/mudbungie/yog/compare/v0.0.93...v0.0.94) - 2026-11-18

### Changes

- Merge remote-tracking branch 'origin/main'
- brazen pin → =0.0.21 and litany pin → =0.0.16: the linked brazen parses the header_commands row key (brazen bl-0839), so a wall's config may derive the claude-cli user-agent from the installed CLI instead of a hand-copied version [bl-ee09]

## [0.0.93](https://github.com/mudbungie/yog/compare/v0.0.92...v0.0.93) - 2026-11-18

### Changes

- ingest a litany release unattended: an hourly workflow moves the litany pin to the newest published litany and the brazen pin to the one that litany names, proves it through ci.yml on a branch, lands it on main, and the release follows [bl-38dc]

## [0.0.92](https://github.com/mudbungie/yog/compare/v0.0.91...v0.0.92) - 2026-11-11

### Changes

- Merge remote-tracking branch 'origin/main'
- retire the punched wire and the envelope: delete src/wire/rendezvous, src/dht, the enroll act and its QR envelope, and section 13's material (REMOTE 15.4) [bl-7a14]

## [0.0.91](https://github.com/mudbungie/yog/compare/v0.0.90...v0.0.91) - 2026-11-11

### Changes

- the offer: offer/offers/approve/decline acts, and the certless registration door on the wire's own listener — one POST that signs a leaf for the device's own public key (REMOTE 15.1, 15.2) [bl-9ea6]
- the server binds every interface on the stated port when its address is not loopback, and the address file is the whole WIRE_HOST list, one endpoint per line (REMOTE 15.3) [bl-52ae]

## [0.0.90](https://github.com/mudbungie/yog/compare/v0.0.89...v0.0.90) - 2026-10-23

### Changes

- Merge remote-tracking branch 'origin/main'
- litany pin → =0.0.15: the embedded litany writes the Procedure: trailer (litany bl-2854) and runs the marks at a child's verdict (litany bl-ef78); the pin steps so a workspace yog drives founds procedure children the forest can read [bl-e262]

### Changes

- litany pin → `=0.0.15`: the embedded litany founds every procedure child with
  the `Procedure: <event>` trailer that bl-009a's forest cut reads, and runs the
  two ref marks at a child's verdict; brazen stays `=0.0.19` on both. [bl-e262]

## [0.0.89](https://github.com/mudbungie/yog/compare/v0.0.88...v0.0.89) - 2026-10-23

### Changes

- a conversation's procedure runs are a reply: per run the role, the message or tool result that fired it, state, epitaph, verdict token, landed file content, tokens and cost [bl-55ea]

## [0.0.88](https://github.com/mudbungie/yog/compare/v0.0.87...v0.0.88) - 2026-10-23

### Changes

- merge origin/main (release v0.0.87) into main
- code follows the noun ruling: crate::engine → server, Engine → Server, engine.lock → server.lock, no compat shim [bl-b220]

## [0.0.87](https://github.com/mudbungie/yog/compare/v0.0.86...v0.0.87) - 2026-10-23

### Changes

- a procedure child leaves the conversations forest: an agent whose founding commit carries litany's 'Procedure:' trailer is answered by no Reply::Conversations row and counted in no direct/members; no wire shape moves [bl-009a]

## [0.0.86](https://github.com/mudbungie/yog/compare/v0.0.85...v0.0.86) - 2026-10-22

### Changes

- pins → brazen =0.0.19 + litany =0.0.14: the catalog read goes live in-process (bare bz --login lists the sign-in catalog; providers is the routing table) [bl-0b4e]

## [0.0.85](https://github.com/mudbungie/yog/compare/v0.0.84...v0.0.85) - 2026-10-22

### Changes

- brazen bl-6feb: providers is the routing TABLE; add the sign-in CATALOG read (op catalog, bare bz --login --json, edition 24); row refusals name the table and its two entry acts [bl-c6e3]

## [0.0.84](https://github.com/mudbungie/yog/compare/v0.0.83...v0.0.84) - 2026-10-21

### Changes

- a conversation's title is the branch's committed 'title' file when one exists: top rung of the §3.3 display ladder, above the litany-stored name [bl-e6ad]

## [0.0.83](https://github.com/mudbungie/yog/compare/v0.0.82...v0.0.83) - 2026-10-18

### Changes

- REMOTE §2 noun ruling: engine → server, litany has no role noun, wall never crosses the wire [bl-3390]

## [0.0.82](https://github.com/mudbungie/yog/compare/v0.0.81...v0.0.82) - 2026-10-14

### Changes

- the queue's held row says which class parked the call only inside its reason sentence, so a seat offers 'pass for this conversation/workspace' on a secret or destructive call and the engine refuses it every time: the held row carries the scopes an answer may take [bl-0da6]

## [0.0.81](https://github.com/mudbungie/yog/compare/v0.0.80...v0.0.81) - 2026-10-14

### Changes

- cargo deny's advisory check is in the per-commit gate, so a RustSec advisory fails every tree the hour it publishes (twice: RUSTSEC-2026-0285, -0349): advisories move out of make check into a daily workflow that mends the lockfile itself and lands it through the one definition of green [bl-8702]

## [0.0.80](https://github.com/mudbungie/yog/compare/v0.0.79...v0.0.80) - 2026-10-14

### Changes

- update Cargo.lock dependencies

## [0.0.79](https://github.com/mudbungie/yog/compare/v0.0.78...v0.0.79) - 2026-10-13

### Changes

- a model pick refused with 'use the Config editors': the sentence names no verb a seat can open, and a model written as a block value in providers.yaml cannot be picked at all — the pick should select the block's key and keep its options, and every refusal that names a remedy should name it as the seat's slash verb (/config) [bl-7ada]

## [0.0.78](https://github.com/mudbungie/yog/compare/v0.0.77...v0.0.78) - 2026-10-13

### Changes

- a turn that merely came to rest is not an ask — 'came to rest — your turn' with a 'seen' choice leaves every finished conversation on the queue, so the seat's ask box is almost always up and the waiting count never reaches zero; only a parked call, a flag, a failure or a question the model asked should queue [bl-778e]

## [0.0.77](https://github.com/mudbungie/yog/compare/v0.0.76...v0.0.77) - 2026-10-12

### Changes

- the sign-in child inherits no display from the engine's service, so bz's browser launch dies — discover the session's display from its sockets when the service has none [bl-bd71]

## [0.0.76](https://github.com/mudbungie/yog/compare/v0.0.75...v0.0.76) - 2026-10-08

### Changes

- the 'llvm-cov phantom' carve-outs were measured under ptrace: re-test each under the llvm engine and drop the ones that no longer hold [bl-0769]
- coverage runs on ptrace, not llvm: tarpaulin 0.35.2 ignores the Makefile's --engine llvm whenever tarpaulin.toml exists (Config::merge never copies engine); set engine = "Llvm" in the toml, delete the dead flag, cover what llvm sees [bl-d147]

## [0.0.75](https://github.com/mudbungie/yog/compare/v0.0.74...v0.0.75) - 2026-09-29

### Changes

- Delegate the per-commit gate to the noodlezoo builder (bl-remote-gate); bump balls to 0.5.13 [bl-1b8d]
- REMOTE §13.3 rung 3 (client-only re-punch at cached endpoints) cannot land when the engine is behind a NAT: the engine's mapping dies with the served stream, so the reframe is a RE-CALL — skip the presence read, write a call from the cached presence, punch — and the held connection is the only thing that keeps a mapping alive [bl-278f]

## [0.0.74](https://github.com/mudbungie/yog/compare/v0.0.73...v0.0.74) - 2026-09-29

### Changes

- the engine serves a punched stream only inside a call's punch window, so a client's re-punch from the port its call named (REMOTE §13.3 rung 3) connects at TCP level and is never served — the punch listener must serve every stream that lands, at any time [bl-5276]

## [0.0.73](https://github.com/mudbungie/yog/compare/v0.0.72...v0.0.73) - 2026-09-29

### Changes

- the rendezvous log says 'call nonce N already punched — no punch' a dozen times over hours with no dial — the said-once rule does not hold across polls that alternate with a quiet empty-inbox outcome [bl-1633]

## [0.0.72](https://github.com/mudbungie/yog/compare/v0.0.71...v0.0.72) - 2026-09-28

### Changes

- the rendezvous loop is silent — no stderr line for any event, and its counters reach no wire reply [bl-355c]

## [0.0.71](https://github.com/mudbungie/yog/compare/v0.0.70...v0.0.71) - 2026-09-25

### Changes

- a live put occasionally draws zero acks and zero refusals after a successful walk (2 in 70 from the deployed engine box) [bl-f519]
- DHT walks take ~12 s (lookup) and ~20 s (put/get, at the 64-query cap) from the deployed engine box since the bl-d00f frontier [bl-d9c1]

## [0.0.70](https://github.com/mudbungie/yog/compare/v0.0.69...v0.0.70) - 2026-09-25

### Changes

- DHT walks still end dark at two rounds ~1 in 3 live, so BEP 44 put/get fail ~4 in 10 from the deployed engine box [bl-d00f]
- hand the rendezvous material to a client — wire-certs writes rendezvous.pub beside pairing.salt and every client leaf, and the §8.4 enrollment envelope carries the engine pubkey and the salt [bl-9043]

## [0.0.69](https://github.com/mudbungie/yog/compare/v0.0.68...v0.0.69) - 2026-09-25

### Changes

- a mainline walk stalls on the bootstrap and reports the routers as the closest nodes (~1 walk in 5 from the deployed engine box) [bl-9408]
- BEP 44 get/put walk from the bootstrap routers, which never answer get — every live publish and poll is dark in one round [bl-f6e1]

## [0.0.68](https://github.com/mudbungie/yog/compare/v0.0.67...v0.0.68) - 2026-09-25

### Changes

- the first live mainline walk — tune dht::Config on evidence from a box whose egress passes UDP/6881 [bl-5d8d]

## [0.0.67](https://github.com/mudbungie/yog/compare/v0.0.66...v0.0.67) - 2026-09-25

### Changes

- presence carries the OBSERVED endpoint — read the reflected address off KRPC replies (BEP 42 `ip`) and publish it beside the route-local one [bl-efae]

## [0.0.66](https://github.com/mudbungie/yog/compare/v0.0.65...v0.0.66) - 2026-09-25

### Changes

- the rendezvous loop and the punch — publish presence, poll the inbox, simultaneous open, held-connection serving [bl-4263]

## [0.0.65](https://github.com/mudbungie/yog/compare/v0.0.64...v0.0.65) - 2026-09-23

### Changes

- bl-speculate run poisons the queue on a box whose bl-speculate is a dev build past 0.5.11: the runner's crates.io 0.5.11 and the local bl-6a84 build hash different gate fingerprints, so an imported PASS never matches and scripts/speculate-gate answers FAIL [bl-5909]
- src/app/balls/tests/glue/ceiling.rs is orphaned: no mod declaration reaches it, so its two spend-ceiling beats never compile or run [bl-862e]

## [0.0.64](https://github.com/mudbungie/yog/compare/v0.0.63...v0.0.64) - 2026-09-22

### Changes

- the price table keyed by (provider, model) with a * row, read and set through the boundary (/prices, /price, /ceiling), and cost beside every token count on the wire — steps, science, rail, workspaces; PROTOCOL 17 [bl-53d1]

## [0.0.63](https://github.com/mudbungie/yog/compare/v0.0.62...v0.0.63) - 2026-09-22

### Changes

- the boundary speaks no workflow verb: a seat cannot list a workspace's workflows, read which governs a conversation, or set the mark [bl-b680]
- the ceiling's second seat — the capability control holds every tool call in a world at or over ui.json ceiling, with the ceiling's own sentence on the mark, so a fleet past the number parks instead of spending to its end [bl-4b48]

## [0.0.62](https://github.com/mudbungie/yog/compare/v0.0.61...v0.0.62) - 2026-09-22

### Changes

- Merge remote-tracking branch 'origin/main'
- the DHT client — bencode, KRPC iterative lookups, BEP 44 get/put, pure client only [bl-df31]

## [0.0.61](https://github.com/mudbungie/yog/compare/v0.0.60...v0.0.61) - 2026-09-22

### Changes

- yog fixture's world has no roles: block in its config lineage, so /effort and /priority are refused in band on every fixture drive: seed the fixture with an assigned worker role [bl-59cf]

## [0.0.60](https://github.com/mudbungie/yog/compare/v0.0.59...v0.0.60) - 2026-09-22

### Changes

- src/boundary/action.rs rests at 298 of the 300 cap with no seam: split it before the next gesture lands on the wall [bl-d255]

## [0.0.59](https://github.com/mudbungie/yog/compare/v0.0.58...v0.0.59) - 2026-09-22

### Changes

- a config gesture missing target.workspace is refused by field name and not by PLACE: the one op in the family where the place is the whole question [bl-edfc]

## [0.0.58](https://github.com/mudbungie/yog/compare/v0.0.57...v0.0.58) - 2026-09-17

### Changes

- update Cargo.lock dependencies

## [0.0.57](https://github.com/mudbungie/yog/compare/v0.0.56...v0.0.57) - 2026-09-09

### Changes

- a routed tool whose input carries a url and no command line is opaque and held on every call: classify it open-world, the class whose meaning is network reach [bl-c6f0]

## [0.0.56](https://github.com/mudbungie/yog/compare/v0.0.55...v0.0.56) - 2026-09-09

### Changes

- an existing workspace's grant still names multi_tool (and any name later retired or unmapped), so the park recurs there: the start-time grant fold prunes names the pinned litany no longer ships, and the intrinsic map judges an envelope by its invocations [bl-d281]
- multi_tool held on every call because a granted built-in had no intrinsic row: the envelope ruling, its real enforcement point, and a guard binding the map to the engine's own grant [bl-d06c]

## [0.0.55](https://github.com/mudbungie/yog/compare/v0.0.54...v0.0.55) - 2026-09-08

### Changes

- the hello states the corpus edition: build.rs compiles corpus/shapes.json's newest stamp into EDITION beside PROTOCOL, both ends write it, the engine reads the peer's [bl-1be7]

## [0.0.54](https://github.com/mudbungie/yog/compare/v0.0.53...v0.0.54) - 2026-09-08

### Changes

- protocol stops churning: PROTOCOL becomes a major, additions are editions in the corpus ledger, readers are grows-only, the hello discovers capability [bl-e598]

## [0.0.53](https://github.com/mudbungie/yog/compare/v0.0.52...v0.0.53) - 2026-09-06

### Changes

- the protocol number's home is a Rust path every gate hardcodes, and yog already moved it: one repo-root PROTOCOL file, built into the constant [bl-3e57]
- pin the next litany (tool-output pagination, cache-prefix hold, prompt --role) and brazen (prompt_cache_key): REMOTE §5.2's unload wording is stale under the prefix hold [bl-9ced]
- steal from hermes and codex: /answer has verdicts but no scope, and a refusal's text to the model is unstated — an operator re-answers the same class of call forever [bl-94a5]
- the learning loop is unreachable from the control boundary: no gesture reads, accepts or rejects a staged proposal [bl-dd88]
- a mistyped enrollment name burns the material: /enroll shreds the key and refuses a second enrollment under one name, and FORCE=1 (a CA rotation) is the only remedy [bl-f867]
- write_exec's failure beat is a race: the child dies before the parent writes, so the error is EPIPE and not the child's own reason — it reddens roughly one close gate in five, repo-wide [bl-4b71]
- an in-flight step reads 'killed' in lernie steps, the one word an interrupt writes: watching a live conversation shows a false interrupt on every step [bl-ab53]
- litany's stop now always takes the children, so the boundary's stop_children field and the 'stop with its children' offer name no choice [bl-6efc]
- every path-rung conversation is named by the engine's own preface, so the roster and the attention queue are a column of identical absolute paths and the start receipt's name addresses nothing [bl-e2ad]
- a destructive routed shell is refused in band to the model, not held for the operator, and the model rephrases past it with cd: 115 MB deleted on a remote box unsupervised [bl-1772]
- the follow lane calls a HELD conversation 'at rest (quiescent)' and exits: the live view is blind at the one moment the operator is the blocker [bl-58bb]

## [0.0.52](https://github.com/mudbungie/yog/compare/v0.0.51...v0.0.52) - 2026-09-06

### Changes

- a tool call held by /revoke never reaches the attention queue: held is null and the row still says 'came to rest — your turn' [bl-511d]
- lernie step <ws> <agent> 3 answers a full frame of absent instead of refusing: the record dir is zero-padded, so a plausible seq reads as a step that recorded nothing [bl-136f]
- a redelivered invocation is unmarked: a foot restart mid-flight ran the command twice on the box and the capture reads as one clean run [bl-0655]
- a conversation that is dead on arrival cannot be diagnosed from any seat: the ops row records exit -2 with empty stderr, and the driver's real refusal is written to state/yog/detached/<ts>-<ws>.err, which no gesture reads [bl-6495]
- a routed tool with no command line is opaque and held on every call: capability.yaml rules: gains a row keyed on the host-qualified name, and the hold names it as the way out [bl-b65d]
- a /revoke floor reaches the compactor and holds its own write_summary: the operator is queued a machinery act they cannot judge, and the floored conversation cannot compact [bl-a821]

## [0.0.51](https://github.com/mudbungie/yog/compare/v0.0.50...v0.0.51) - 2026-09-06

### Changes

- a PROTOCOL bump publishes ahead of its consumers, so every release window leaves the suite un-composable: today crates.io holds engine 15, foot 14, seat 13 [bl-bca2]

## [0.0.50](https://github.com/mudbungie/yog/compare/v0.0.49...v0.0.50) - 2026-09-06

### Changes

- pin litany =0.0.11 and brazen =0.0.17: Fx.tool_id, stop children retired, remember built-in, from_name on deposits, max_output_tokens role key, OutputTruncated is a failure not a rest [bl-ebef]
- there is no doctor: the engine holds every fact needed to answer 'is this box wired up' and no gesture asks them all at once [bl-28f4]
- no conversation can start on main: birth asserts the clients grant that no lineage describes, and litany refuses the run at every prompt [bl-7d33]
- a deposit records no client identity: every seat's message is 'from: user' and the ops trail has no client field, so a shared workspace cannot say who said what [bl-e59e]

## [0.0.49](https://github.com/mudbungie/yog/compare/v0.0.48...v0.0.49) - 2026-09-06

### Changes

- a failed start leaves a half-created workspace directory, and every later start on that name is refused unknown workspace with no remedy [bl-1af5]
- the follow lane carries only the model's prose, so an operator watching an agent administer their machines sees nothing about what is being run on them [bl-5305]

## [0.0.48](https://github.com/mudbungie/yog/compare/v0.0.47...v0.0.48) - 2026-09-06

### Changes

- birth grants clients to the roles that work, never to machinery: after bl-52b7 no role in an existing or new workspace can reach a foot until providers.yaml names clients [bl-0460]
- the conversation-name mint is seeded from a one-second wall clock, so two conversations started in the same second are minted the same name and every seat verb then addresses neither [bl-d88f]
- the sign-in refusal offers rows that can never ready a wall, and never names the role-assignment remedy its own module doc describes [bl-8523]
- the enroll envelope carries the engine's own wire/address verbatim, so a device that reaches the engine by any other route is enrolled pointing somewhere it cannot dial [bl-fec6]
- a fresh box has no git identity, so the first start dies with a verbatim git error dump instead of a named prerequisite [bl-c28c]
- the README never says how to install yog: cargo install appears nowhere, though the published crate installs clean from a bare container in under a minute [bl-f8e3]
- the sign-in door passes on any credentialed row in the wall while the roles name an uncredentialed one, so a new workspace's first conversation is born dead [bl-58e7]
- the foot enrolment the binary's own help teaches is a dead end: wire-certs WIRE_LEAF mints a leaf registered in no workspace, the foot then advertises into nothing in silence, and /enroll refuses to repair it [bl-6b14]

## [0.0.47](https://github.com/mudbungie/yog/compare/v0.0.46...v0.0.47) - 2026-09-06

### Changes

- the attention queue is two thirds compactors: engine machinery says 'came to rest — your turn' beside the conversations the operator started [bl-3592]
- a conversation aimed at a project directory reads a different bl store than its operator, and reports the board empty [bl-262a]
- a conversation the seat was just handed is answered 'unknown conversation' for a second or two: start-then-follow fails every time it is typed [bl-802a]
- a seat whose client leaf is not registered in any workspace is answered with an empty roster, not a refusal: 'not enrolled' and 'nothing here' are the same reply [bl-2a84]
- a second engine on one world does not exit when its listener cannot bind: two mailboxes mint colliding inv-N handles, so a routed tool call answers "not in flight" or hands back another invocation's capture [bl-1d9b]

## [0.0.46](https://github.com/mudbungie/yog/compare/v0.0.45...v0.0.46) - 2026-09-06

### Changes

- a workspace created from the engine's own box is invisible to that box's seat, and no verb registers an existing leaf: wire-certs mints a window leaf that /enroll cannot adopt [bl-bd48]
- the failure clause is cut at 120 chars with no elision mark, so a truncated remedy reads as a whole sentence [bl-8550]
- /config brazen on a newborn workspace fails with a bare "No such file or directory (os error 2)": the wall's brazen directory is never created, and a seat cannot mkdir on the engine's box [bl-8c06]

## [0.0.45](https://github.com/mudbungie/yog/compare/v0.0.44...v0.0.45) - 2026-09-06

### Changes

- the path rung's goal preface tells the agent not to trust its cwd — which IS the bound directory — and one run answered by running `find /` for the file and finding three sibling copies [bl-fea6]

## [0.0.44](https://github.com/mudbungie/yog/compare/v0.0.43...v0.0.44) - 2026-09-06

### Changes

- the compactor's empty grant is not a confinement: `clients` is injected for every role, so a compactor loaded a foot's bash and ran 30 shell commands inside the engine's own worktrees [bl-52b7]

## [0.0.43](https://github.com/mudbungie/yog/compare/v0.0.42...v0.0.43) - 2026-09-06

### Changes

- a foot's tool is classified by name, so a routed shell is open-world and passes: the destructive and secret floor does not reach the machine the foot administers [bl-72bd]

## [0.0.42](https://github.com/mudbungie/yog/compare/v0.0.41...v0.0.42) - 2026-09-06

### Changes

- the same-box seat still cannot be provisioned from anything the suite says: bl-e058 closed the engine half, and the seat's refusal names no remedy [bl-98ef]

## [0.0.41](https://github.com/mudbungie/yog/compare/v0.0.40...v0.0.41) - 2026-09-06

### Changes

- the native reconciler restarts the engine onto ANY replaced binary, so a main-tip build lands on the operator's live engine unattended [bl-6b27]

## [0.0.40](https://github.com/mudbungie/yog/compare/v0.0.39...v0.0.40) - 2026-09-06

### Changes

- a native-binary box has no CD: the deployment seats only the container shape, so a laptop engine is hand-launched and never upgrades [bl-8ea9]

## [0.0.39](https://github.com/mudbungie/yog/compare/v0.0.38...v0.0.39) - 2026-09-05

### Changes

- pin litany =0.0.10: follow-the-tip re-cuts descriptions at every step boundary, meta.json records config_commit/workflow_commit, and litany workflow bare is a read [bl-f4ae]

## [0.0.38](https://github.com/mudbungie/yog/compare/v0.0.37...v0.0.38) - 2026-09-04

### Changes

- budgets' spend fold still approximates the prompt as input.max(cached): brazen 0.0.10's input_total_tokens is the served figure, so read it where a line carries it and keep the max only as the pre-0.0.10 fallback [bl-bf8b]

## [0.0.37](https://github.com/mudbungie/yog/compare/v0.0.36...v0.0.37) - 2026-09-04

### Changes

- capability.rs re-judges two facts brazen now publishes: the tools match is brazen's Protocol::shapes, and the ollama context caveat's premise died at 0.0.10 [bl-b6c9]

## [0.0.36](https://github.com/mudbungie/yog/compare/v0.0.35...v0.0.36) - 2026-09-04

### Changes

- pin the litany release that carries brazen =0.0.10, and brazen =0.0.10 with it: one brazen in the graph [bl-d58d]
- the fullness denominator is dark until hand-declared: if it should prefer the window brazen served, the shape is a read-time query over the model cache [bl-9c8a]

## [0.0.35](https://github.com/mudbungie/yog/compare/v0.0.34...v0.0.35) - 2026-09-04

### Changes

- the Prompt door says sign in first: the bl-1fd0 rung has one home, and it is the fire every seat passes [bl-2291]

## [0.0.34](https://github.com/mudbungie/yog/compare/v0.0.33...v0.0.34) - 2026-09-03

### Changes

- python joins the engine-act set, the re-exec target answers litany's invoke verb, and routed spawns carry LITANY_TOOL_ID [bl-fe43]
- the login spawn's own doc names wall::pairs, but the flow read moved it to one wall::env lens [bl-4911]

## [0.0.33](https://github.com/mudbungie/yog/compare/v0.0.32...v0.0.33) - 2026-09-03

### Changes

- the flow follows the row: fire the device flow where brazen's table declares a device endpoint [bl-7c9f]

## [0.0.32](https://github.com/mudbungie/yog/compare/v0.0.31...v0.0.32) - 2026-09-03

### Changes

- the mailbox lease is unbounded and an exhausted one is silent: count hand-offs, answer the fourth read in doubt as a capture of the engine's own, and name the restart in the spent-handle sentence (REMOTE §5.6, rulings 2 and 3) [bl-8016]

## [0.0.31](https://github.com/mudbungie/yog/compare/v0.0.30...v0.0.31) - 2026-09-03

### Changes

- a blank goal sends: bl-6191's 'a blank goal never sends' invariant was carried by actions::goal_present, which nothing called, so no door refuses an empty prompt [bl-54c1]

## [0.0.30](https://github.com/mudbungie/yog/compare/v0.0.29...v0.0.30) - 2026-09-03

### Changes

- the derived cadence periods a seat must honour cross no boundary: wound_grace, ASK_PERIOD's siblings [bl-776a]

## [0.0.29](https://github.com/mudbungie/yog/compare/v0.0.28...v0.0.29) - 2026-09-03

### Changes

- the per-client pane document is written by nothing and answered to nobody: REMOTE §7 glass facts have no boundary act [bl-f936]
- fan's lib beats fork inside balls: Attempt::open/resume/deliver leave the ETXTBSY class open after bl-6bf5 [bl-fd28]

## [0.0.28](https://github.com/mudbungie/yog/compare/v0.0.27...v0.0.28) - 2026-09-03

### Changes

- §9.5's typed config settings are derived and answered to nobody: config_edit::form has no carrier [bl-dc3f]
- the §6 desktop escalation derives on the engine and reaches nothing: src/alert has no caller and no boundary spelling [bl-09ef]

## [0.0.27](https://github.com/mudbungie/yog/compare/v0.0.26...v0.0.27) - 2026-09-03

### Changes

- seat-shaped derivations still in the server with no boundary spelling: drafts, enabled, the name preview, the fork composer [bl-7cc8]

## [0.0.26](https://github.com/mudbungie/yog/compare/v0.0.25...v0.0.26) - 2026-09-03

### Changes

- the §7.3 failure banner has no carrier: the ops reply hands out raw rows and every classification stays server-side [bl-4d81]

## [0.0.25](https://github.com/mudbungie/yog/compare/v0.0.24...v0.0.25) - 2026-09-03

### Changes

- the spawn lock is not the binary's: multiplex's in-process balls/litany forks copy fixture write fds, and every write-then-exec test is an ETXTBSY victim [bl-6bf5]

## [0.0.24](https://github.com/mudbungie/yog/compare/v0.0.23...v0.0.24) - 2026-09-03

### Changes

- two tests are load-sensitive: boundary::login's a_lane_ends_when_the_run_it_was_reading_is_gone and boundary::consumer's the_boot_answers_a_dead_claimants_gesture_in_doubt fail under gate contention, green on re-run [bl-5510]

## [0.0.23](https://github.com/mudbungie/yog/compare/v0.0.22...v0.0.23) - 2026-09-03

### Changes

- a pin is answered but no gesture writes one: ui.json's pinned list has no boundary act [bl-b986]
- a pin is answered but no gesture writes one: ui.json's pinned list has no boundary act [bl-b986]

## [0.0.22](https://github.com/mudbungie/yog/compare/v0.0.21...v0.0.22) - 2026-09-03

### Changes

- the world's agent-tool shims assume a filesystem that executes what yog writes [bl-6a6a]
- the §8.5 line's in-process query arm still resolves over the frame's cached derivation, so a wall born this instant refuses for one pass [bl-ab32]
- RECURRENCE of bl-22ab: /search rows address workspaces and projects by engine path, so a hit cannot be fed to the gesture whose keys it spells [bl-ef16]

## [0.0.21](https://github.com/mudbungie/yog/compare/v0.0.20...v0.0.21) - 2026-09-03

### Changes

- multiplex landing repair test fails with NotFound on the balls clone path — /var vs /private/var canonicalization is the suspect [bl-2f8b]

## [0.0.20](https://github.com/mudbungie/yog/compare/v0.0.19...v0.0.20) - 2026-09-03

### Changes

- the attention lane: Query::Attention answered as a sequence by a holding intake — frames replace, written on change at the worker's republish (REMOTE §14.1) [bl-09aa]

## [0.0.19](https://github.com/mudbungie/yog/compare/v0.0.18...v0.0.19) - 2026-09-03

### Changes

- the server leaf covers one host, and widening it costs the whole CA [bl-52f4]

## [0.0.18](https://github.com/mudbungie/yog/compare/v0.0.17...v0.0.18) - 2026-09-03

### Changes

- a refused conversation's transcript is still empty: the wound has no seat where the operator is reading, and the vocabulary for it is dead in production [bl-015b]

## [0.0.17](https://github.com/mudbungie/yog/compare/v0.0.16...v0.0.17) - 2026-09-03

### Changes

- the sign-in is a boundary act: Action::Login runs bz on the ENGINE inside the named workspace's wall, and a follow-class read streams its lines to any seat [bl-c285]
- the image gate's config surface is silently empty under docker: one --format template, no History field, one newline past the emptiness check [bl-09d4]
- a child conversation's /agent answers with its root's spend under an attribution that says one conversation, so a subagent's cost cannot be read [bl-131d]
- the follow-lane engine test is sleep-timed and dies under parallel gate load: said == [] where the tail should have three frames [bl-b8c8]
- a self-provisioned engine's bound port is knowable by nobody: the :0 answer was handed to the window in RAM, and the window left with bl-7942 [bl-e058]
- the engine reaps no connection whose peer vanished without a FIN: the serve thread and its presence refcount are held forever, so the roster says present for a box that is gone [bl-1421]

## [0.0.16](https://github.com/mudbungie/yog/compare/v0.0.15...v0.0.16) - 2026-09-02

### Changes

- /seen is a write whose help reads as a read: it clears the badge for the selected conversation and its receipt is the queue without it [bl-5cfe]
- the mint tells the operator to file material under the leaf's name; the seat routes on the workspace's [bl-686c]

## [0.0.15](https://github.com/mudbungie/yog/compare/v0.0.14...v0.0.15) - 2026-09-02

### Changes

- drive preflight refuses on a world-seed file no founded world holds: template/providers.yaml is an operator override, and it gates the whole drive family [bl-85ea]

## [0.0.14](https://github.com/mudbungie/yog/compare/v0.0.13...v0.0.14) - 2026-09-02

### Changes

- a lost boundary reply has no safe recovery: re-deposit can repeat a completed non-idempotent action [bl-d1f1]

## [0.0.13](https://github.com/mudbungie/yog/compare/v0.0.12...v0.0.13) - 2026-09-02

### Changes

- the advertise reply cannot say whether it stored, so a foot re-presenting its set heals silently and still never learns it was disarmed [bl-66d4]

## [0.0.12](https://github.com/mudbungie/yog/compare/v0.0.11...v0.0.12) - 2026-09-02

### Changes

- auto-merge release PRs: the release is already CI-gated post-merge, so merge the bot PR on arrival [bl-1c05]
- the ghcr image push job does not exist: §10.1 names the registry and the authority, and nothing performs it [bl-6b96]
- a tool host channel that drops is never redialled: the fan-out treats a dead thread as a dropped sender, so one network blip permanently silences that engine's tools until the process restarts [bl-0a74]

## [0.0.11](https://github.com/mudbungie/yog/compare/v0.0.10...v0.0.11) - 2026-09-02

### Changes

- unattended engine CD: reconcile the box against ghcr released tags, restart only when the boundary says idle [bl-4e3c]

## [0.0.10](https://github.com/mudbungie/yog/compare/v0.0.9...v0.0.10) - 2026-09-02

### Changes

- classify every help row control|machine and publish it through the corpus (docs/PARITY.md sec 2-3) [bl-8758]
- fixture worlds: named deterministic world states a client harness can dial and render [bl-8741]
- the workspace's current role tuning is unreadable from a seat: controls cannot load what is actually set [bl-2410]
- the third boundary roster is at the 300 wall too: Query rests at 298 and the §9 config reads are the untaken fold [bl-719a]

## [0.0.9](https://github.com/mudbungie/yog/compare/v0.0.8...v0.0.9) - 2026-09-01

### Changes

- the boundary speaks effort and priority: two role-tuning gestures, and the providers rows state the capability — one PROTOCOL bump [bl-23bd]
- the two boundary rosters are at the 300 wall: Action 295 and Reply 297, and an enum has no seam [bl-92d3]

## [0.0.8](https://github.com/mudbungie/yog/compare/v0.0.7...v0.0.8) - 2026-09-01

### Changes

- the boundary still speaks fork-is-the-freeze: /retarget's surface and REMOTE predate litany's follow-the-tip ruling [bl-e654]
- a newly primed project refuses for a whole sweep: bl-6c9e made workspace birth a barrier and left the project noun on the cached set — and no gesture answers which project names exist [bl-3377]
- the terminal seat tells the operator to focus a workspace it cannot focus, and never names --ws: the flags exist only in a refusal that missing-target refusals do not print [bl-e66f]
- /flag raises no attention item: it writes one exit-0 ops row and the §6 predicate reads no ops row, so the monitor's floor grant signals where nobody looks [bl-6f2f]
- /prompt discards the prepared prefill, so a composer-less seat fires a path rung with no working-directory headline and a ball rung with no ball [bl-06a1]
- a conversation refusing at the provider rung is silent at every seat: drivers launch, every model call fails, and the operator reads nothing [bl-9b88]
- a path-rung conversation's deliverable is invisible at the boundary: /files promises work products and lists none, /work-diff is empty, and neither says why [bl-1015]
- the worktree lane's refusal sends the model to the loaded lane, which runs a workspace-subject build in the foot's inherited process cwd — the conversation reports done and the bound directory is empty [bl-68e1]
- nothing ships an implementation of the shipped worker grant's worktree tools, so a default install offers apply_patch/bash/read_file to every model and answers none of them [bl-5710]
- the wire refusals name commands the operator cannot run: 'make wire-certs' on a box with no checkout, and env-only settings spelled as argv that yog wire-certs accepts, ignores and calls success [bl-a0dd]
- /enroll's ':0' refusal prints a wire-certs remedy that always refuses on the box it is printed for, and omits the restart the new address needs [bl-a6b7]
- the provider pane re-derives brazen's credential column from a file probe, so an ambient credential renders as 'not signed in' with a Login button [bl-dba3]
- no conversation search: a client can only scroll [bl-764a]
- roster rows carry no time: a phone's conversation list cannot say when anything last moved [bl-b7d9]
- the /enroll grade word is certificate jargon at the glass — accept and explain the brands [bl-427b]
- a same-name enrollment refuses without teaching the design: one device, one leaf — an operator leaf already serves the seat AND the tool host [bl-7a4a]

## [0.0.7](https://github.com/mudbungie/yog/compare/v0.0.6...v0.0.7) - 2026-08-31

### Changes

- EXIT the litany interim git pin: flip Cargo.toml back to a registry pin and delete deny.toml's allow-git entry when litany next publishes [bl-f91a]
- the follow lane's frame is called a `delta` and carries the whole accumulated answer: 20x wire amplification on a 416-byte reply, quadratic in the answer's length [bl-3655]
- a conversation refused at the provider rung paints as `stopped` with an empty transcript and an empty-stderr trail row: only /steps carries auth_failed, and `stopped` is the word /stop already owns [bl-b43b]
- the advertised set is last-writer-wins on the client identity: a second connection can blank a live foot's tools and neither end is told [bl-1462]
- the mailbox loses an invocation at hand-off: `taken` is a latch set at the drain, so anything posted into a parked read whose peer already died is consumed and never redelivered [bl-e658]
- the total router left the shipped worker grant dead: seven of eight granted tools refuse, taking subagents, agent messaging, skills and the conversation's own worktree with them [bl-77be]
- a conversation's first driver can load a remote tool but can never call one: `prompt` mints the agent, so `Injection::driving` is None and `tools()` declares only `clients` [bl-fd24]
- seat.sh ships a name docker will not run: podman save embeds the localhost/ prefix, docker load restores it, and the unit points at the bare tag — the deploy prints success over a crash-looping engine [bl-0719]
- a boundary Action to mint a client leaf, so a trusted seat can bootstrap a new device [bl-f4e3]

## [0.0.6](https://github.com/mudbungie/yog/compare/v0.0.5...v0.0.6) - 2026-08-30

### Changes

- the deploy path seats a binary unit while the server now runs the image: make deploy would overwrite the cutover [bl-c6e2]
- the config family carries its workspace inside target, and the workspace-slot table does not read it: a config act at a renamed remote workspace edits the wrong wall's file [bl-523f]
- the clients tool can load but never unload: the per-agent loaded document only grows, and a finished host rides every later assembly [bl-3455]
- the server ships as an OCI image: the UI-free binary, its XDG mounts, and the wire material it never carries [bl-10f9]
- server severance: yog ships UI-free and inert by default [bl-7942]
- the codec emits a conformance corpus: one canonical fixture set every client replays, so an implementation miss fails a fixture instead of shipping [bl-32cb]
- the compactor's procedure pair routes to the tool host under the inverted seam, and the engine cannot decide where they belong [bl-dfce]
- engine rename: lernie becomes litany [bl-9905]
- enforce the foot grade: read it off the leaf, mint it, and raise on it at the chokepoint [bl-7ff3]
- version the wire: handshake protocol version, fail-closed on mismatch [bl-a670]
- a start fired at a remote workspace resolves its path with unwrap_or_default and posts the act at an empty PathBuf: silent misfire, bounce to home, no refusal painted [bl-e349]
- decompose 2/10 — src/boundary/ production: the seven §8.5 chokepoint files at 262-293 lines, the surface every §8.2 act routes through [bl-c088]
- a conversation the removed ceiling already killed has no stated way forward: the frozen budgets: still binds it and the exhausted mark parks it, so the §11 wound names no remedy [bl-d710]
- a crashed tool window paints nothing — the third member of the swallowed-error class, and the only one that reads as an idle conversation [bl-abba]
- detached-row failure should be a state predicate, not sink content: apply the driver.log rule to the stderr sink [bl-b95e]
- decompose 9/10 — the §7 fleet tier and the substrate tail: twenty-one files at 251-291 lines [bl-063b]
- decompose 5/10 — src/shell/ outside acceptance: eleven window files at 250-294 lines [bl-49cc]
- decompose 4/10 — the REMOTE transport: src/wire/, src/tool_host/, src/engine.rs, seven files at 251-289 lines [bl-eae9]
- decompose 7/10 — src/git_tree/, src/nav/, src/start/, src/config_edit/, src/model_pick/: twelve files at 253-290 lines [bl-fae3]
- decompose 8/10 — the paint tier: src/theme/, src/ui_state/, src/paint_probe.rs, src/inspector/, src/rail/, src/steps_view/, ten files at 250-294 [bl-5aae]
- decompose 6/10 — src/app/ and src/transcript/: thirteen derivation and chat files at 251-292 lines [bl-3b22]
- decompose 3/10 — src/boundary/**/tests/: eleven §8.5 corpora at 260-296 lines [bl-a473]
- VISION promises model and skill selection from ball tags, but fleet birth discards tags [bl-380f]
- the start pane invites a goal that cannot possibly run: on a wall with no usable provider, the first rung must be provider sign-in, not a text box [bl-1fd0]
- one asker per channel: the window attaches to every entry; poster routes acts, lane and searcher follow the focused channel (REMOTE §8.2) [bl-670c]
- decompose 1/10 — src/shell/acceptance/: ten drives at 250-291 lines, on the surface the REMOTE §8.2 window chain must add coverage to next [bl-dd00]
- the window's model composes one snapshot slice per channel: union roster, origin labels, collision refusal (REMOTE §8.2) [bl-028a]
- a test-thread set_env tears the process environment: a peer thread's spawn sees a nul byte and the run fails on a test that is not broken [bl-419d]
- multiple armed projects have no world-level concurrency or whole-day spend ceiling [bl-a80a]
- src/boundary/reply/tests/mod.rs carries a second copy of tests/rows.rs — five row-encoder beats, three of them verbatim [bl-9d34]
- 307 of 1112 files are over the 200-line pre-split band and three sit exactly on the 300 wall — split for real, and stop the doc asserting a census it cannot know [bl-b278]

## [0.0.5](https://github.com/mudbungie/yog/compare/v0.0.4...v0.0.5) - 2026-08-23

### Changes

- yog seat / yog tool-host resolve the gesture's workspace over entries; flat stays the box's own root (REMOTE §8.2) [bl-4e31]
- the lib suite dies with SIGPIPE roughly one run in four under full parallel load, killing the whole test process mid-run [bl-3792]
- issue an extra client leaf under a stated common name — the host half of provisioning an entry (REMOTE §8.2) [bl-64a7]
- wire entries: read <yog-data-root>/wire/workspaces/<leaf>/ as client-side workspace material (REMOTE §8.2) [bl-5b68]
- yog serve has no graceful stop: it parks with no signal handler, so a SIGTERM kills in-flight turns outright and every restart is destructive [bl-269a]
- output-limit exhaustion is classified as clean quiescence, leaving an empty answer and a Nudge that cannot advance [bl-fb87]
- the deployment defers a restart for a reason that stopped being true: the pinned lernie already settles a crashed tool window, and a wrong reason is how a right mechanism gets deleted [bl-286b]
- mint the follow lane: streamed output reaches the glass at write cadence, the tail's one held read beside the pull asker [bl-73e7]
- yog has no deployment recipe for a headless server: no service unit, no auto-update from the registry, and an unconditional restart kills an in-flight turn [bl-bf35]
- a benign driver notice on the detached sink is rendered as the §7.3 failure: detached rows equate stderr with death [bl-1296]
- remove ball Move end to end: both carriers, the codec arm, reassign, and the submenu machinery it alone justifies [bl-6c28]
- the start window has no coherent address: sends bounce or wedge the claim, the queue is empty, drafts are destroyed, and a double Enter mints one name twice [bl-56c6]
- sidebar content ratchets the panel to its half-window ceiling: the drag snaps back and the clamped seam shows the translucent clear color [bl-0424]
- a tall conversation list evicts the navigator's tail and both delete dialogs bury their own fire button [bl-86a5]
- the queue paints two rows for one sent message: the echo never yields to the real deposit [bl-78d8]
- the speaker label wears body ink on the body's own line — role hue never reaches the prefix [bl-f3fc]
- the conversation preview is the assembled context's head, not the operator's payload [bl-368d]
- a healthy send flashes the orphaned-mail alarm: wound_grace under-covers the rising edge and the send never schedules its own catch-up [bl-18e8]
- two spawn/stream races behind spawn_guard resurface under full-suite load: delete-census fail-closed and the sign-in-stream wall test flake ~1 in 5 [bl-6397]
- the remote teleoperator cannot set priority, blockers, hierarchy or tags—the facts its fleet schedules [bl-dbde]
- REGRESSION of bl-8c2d: run-unseeded still expects CONFIG where the current default correctly returns AUTH [bl-6244]
- /ops help says every gesture is recorded, but boundary queries leave no audit row [bl-5cbc]
- REGRESSION of bl-f5f6: /attention returns an engine path that remote gestures cannot reuse [bl-22ab]
- scoped snapshots drop real armed-fleet facts, so /board shows drones but not the policy running them [bl-8bf6]
- a failed fleet drone wedges forever without a lease and retries the same ball forever with one [bl-3988]
- replacing a live yog executable rewrites tool-control to an impossible '(deleted)' path [bl-f558]
- fleet birth failure strands the claim, records spawn success, and leaves no conversation to repair [bl-ab13]
- help serve still describes the retired pre-self-provisioning wire behavior [bl-6e0c]
- the spend figure charges a cached prompt slice twice on OpenAI- and Google-shaped providers, so $ spend and the §3.5 ceiling read up to 2x high [bl-6621]
- the whole-tree ceiling nobody set: workspaces born before lernie's template fix froze budgets: into config/default, so a yog-dispatched conversation dies against a cap invisible everywhere yog looks [bl-56af]
- a default install has no browser-login row — 'sign the sphere in' resolves to the config editor, not bz --login; is that the intent? [bl-8c2d]
- consume the two-word PascalCase mint: bump the lernie pin once the release carrying it lands [bl-0219]
- compaction now says so at every secondary reader: science states the compacted bound, search names the deleted span, the monitor window quotes the summary (the VISION 4.9 ruling), and the message count is the counter's high-water [bl-fde5]
- the models: entry collapses to the id and its context_window: two columns with no reader and the §9.2 gate over one of them are gone — write less, read the same [bl-3ffa]
- Cargo.toml declares no include/exclude, so docs/ design commentary (DESIGN, VISION, QUALITY, REMOTE, STORIES) ships inside the crate to crates.io [bl-8340]
- V3 seat: the fan group in the window — pick N, compare candidates, judge/synthesize/deliver affordances; graduates the Adjudicator story [bl-77bc]
- the transcript is a readdir of a directory compaction DELETES from, and yog reads no summary/**, so a squashed span is silent — derive the gap, paint what replaced it [bl-7bd2]
- the models.yaml half of a pick was inert: lernie retired the models: table, so the pick is ONE write and context_window's one home is stated [bl-d9cb]
- a fired start is not selected until its branch lands: the echo mints a row nothing focuses, so the operator's own new chat sits unhighlighted behind the birth placeholder [bl-2e8f]
- confinement's writable set derives the bound project repo, so a confined drone can deliver its own ball [bl-34b1]
- a step that dies on a request-shape decline offers no remedy: config_edit::fault classifies only Config-kind failures, and brazen rejects tools with ParseInput [bl-5252]
- one conversation addressing at the boundary: an agent id or the unique stored name, resolved once ahead of both chokepoints [bl-49bc]
- attempt science projection: one derived headless query joining frozen inputs, refs, usage, and outcome [bl-40ab]
- drive harness decay: the S5 collapse and S8-T4 no-write beats still read ui.json for the collapsed set, which bl-8bbc moved to the per-seat pane document [bl-9df2]
- an agent's own marks space owns its worktrees too: the bl arm stands its process in the space, so bl-delivery's territory folds off the space's XDG_STATE_HOME [bl-c21d]
- Ollama's context is the server's, not the model's: state the caveat and the remedy, pin brazen's silence with a test (upstream bl-f19d) [bl-671d]
- wire the missing OS confinement backend for unattended agents [bl-bca4]
- a workspace whose birth died mid-way can never be prepared again: the name is wedged and the refusal names the wrong reason [bl-c9d2]
- self-provision requests 127.0.0.1:0 so instances never contend, and a wireless window paints its refusal instead of opening inert [bl-dc14]
- the bare yog bl and lernie namespaces stand their process in the world: one set_env at the arm, so no namespace verb reaches ambient substrate [bl-81c9]
- /model accepts claude-code although every yog request carries tools its protocol rejects [bl-3d22]
- the drill-in record picker cannot open stderr.log or driver.log: a long driver error is unreadable in-window [bl-83d6]
- workspace birth IS a barrier: the boundary's intake resolves names over the live enumeration, not the derivation's cached copy [bl-6c9e]

## [0.0.4](https://github.com/mudbungie/yog/compare/v0.0.3...v0.0.4) - 2026-08-15

### Changes

- V3 Adjudicator core: Deliver candidate, the derived acceptance mark, and the fan's candidates on the work-diff; judge/synthesize ride V2 [bl-c2bd]
- CI-only coverage red on main since the lernie 0.0.10 lockfile change: tarpaulin misattributes transcript/spine.rs's multi-line hline call (87-88) as uncovered — bind the stroke, one-line the call [bl-914f]
- consume lernie 0.0.10: the chat-wedge fixes (alternation-wide unpaired decline, crash settlement at the drive boundary) [bl-4c1f]
- REGRESSION of bl-52ed: tool-host is the only top-level command that rejects --help [bl-4667]
- three engine/wire tests bind the fixed loopback port, so the suite cannot pass on a box where yog is running [bl-4c50]
- an unanswered delivered message with no live driver paints nothing: the chat just stops — derive the dead-driver banner, and finally read driver.log [bl-ace6]
- BLOCKED on lernie bl-b98d — composer send-and-interrupt: Ctrl+Enter (and a button) interrupts the agent and triggers on the new message [bl-a33d]
- :remote a_stop_ends_the_wait_on_the_tool flakes under full-suite load: a sleep/poll race, seen three times across three gates in one day [bl-3a88]
- the speculate/CI runner intermittently dies with 'cargo_tarpaulin: Failed to run tests: Attempting to handle tarpaulin being signaled' — a runner-side kill that reads as FAIL and poisons the verdict cache for that tree [bl-673a]
- the Actions token cannot write refs, so release-plz publishes to crates.io and then fails to tag: v0.0.3 shipped untagged (403 'Resource not accessible by integration') [bl-1e88]
- world tools: add the yog shim — a responder (and any world agent) cannot call 'yog gesture' today [bl-8398]
- speculate.yml restates the balls pin and a dead billing premise: derive the version from Cargo.toml, bump the substrate to 0.5.11 [bl-71c4]

## [0.0.3](https://github.com/mudbungie/yog/compare/v0.0.2...v0.0.3) - 2026-08-15

### Changes

- REMOTE read path: the accessory tail, part two — the ball-and-spend family, the fire-time gates, the misc singles, and staleness's clock [bl-b4b5]
- REMOTE read path: the accessory tail — every remaining in-process read is an unspelled Reply (mark seats, flight strip, the ball-and-spend family, fire-time gates, altitude-0 chrome) [bl-296f]
- REMOTE read path: the seat's own Query::Agent — the last in-process read, and the rendering ruling it needs [bl-48ae]
- REMOTE class 2: focus by name, and the raise that focuses a workspace the enumeration has not read [bl-7407]
- REMOTE read path: migrate the whole §11 inspector family onto the wire, and spell config-frozen-at [bl-13f9]
- REMOTE read path: the conversation-list and inspector folds want the answer at a different altitude; the tab bar wants name-keyed focus [bl-44e9]
- REMOTE 9.8 residual: the last four in-process acts — Message, the Prepare/Prompt doors, the 3.6 deletes, the slash line's act arm [bl-1747]
- REMOTE read path: the reads left in process are blocked on a viewport fold, an addressing change, or a synchronous consumer [bl-f297]
- REMOTE 9.7 residual: the window's gestures still dispatch in process — the wire needs an asynchronous receipt [bl-4841]
- the landing repair's idempotence test fails intermittently on macOS: converge's first pass returns NotFound [bl-1ce0]
- REMOTE 9.7 residual: migrate the window's remaining reads onto the wire, surface by surface [bl-adcb]
- macOS main is red in the wire era: ~15 failures in test_support wire cert minting plus two stragglers — macOS-only, unrelated to git identity [bl-8626]
- REMOTE 1.2 vs 4.1 RULED: the local window is a wire client of localhost — implement the read path over loopback mTLS [bl-ae05]
- the runner has no git identity, so multiplex_bl's close leg fails on every CI/speculate build [bl-ff85]
- tool hosts III — the routing leg and the client-side executor: an invocation crosses to a tool host and the capture comes back (REMOTE §5, §9 step 7) [bl-024b]
- tool hosts II — the clients tool, loading, and routing: agents see and drive a tool host's advertised tools (REMOTE §5) [bl-c907]
- tool hosts I — advertisement and presence: a tool host's set lands in its registration, liveness is connection RAM, the workspace surface renders both (REMOTE §5) [bl-4e08]
- REMOTE §9.5 residual — the window becomes a seat: the frame's read path rides the wire [bl-ccf7]
- REMOTE §9.6 — registration and scoping: the per-workspace client registry, reply filtering, auto-registration on create, per-seat ui.json split [bl-8bbc]
- REMOTE §9.5 — the wire: mTLS listener in 'yog serve', client transport in the shell, the window becomes a seat of loopback [bl-b6fa]
- REMOTE §9.4 — the shell paints only boundary payloads: retire the raw GitTree/Agent imports from paint code [bl-1eb0]
- REMOTE §9.3 — name-based addressing: PathBuf leaves the boundary types; the wire spelling is the name, resolved at the dispatch chokepoint [bl-f5f6]
- I3/§5.2 promise a 24 h sweep of `.yog-tmp-<pid>` leftovers; only the stage-dir half was ever written [bl-e47c]
- §12's module map states three rules about itself that nothing holds: line counts drift in 90 of 147 rows, ~75 rows are out of sort order, 24 test modules carry rows [bl-273c]
- drive beat for the unseeded first turn: S0 step 5 has never been driven by any wire beat [bl-9e10]
- one-time sweep: DESIGN sentences that describe a mechanism nobody wrote [bl-9639]
- the shared drive 'gesture' helper has no deadline: a yog that dies mid-run hangs every windowed verb forever instead of failing [bl-5cf7]
- :CONTROLS is a hand-listed scan with ID_IDENTS' failure mode: a new widget constructor is silently unpoliced [bl-8e7a]
- a named sender's deposit still paints the raw id: header_line floors it at ladder rung three and never asks the name fact [bl-b6d0]
- REMOTE §9.2 — Reply gains a strict decode side, with encode-decode round-trip tests over the whole Reply surface [bl-7067]
- consecutive_fires beat is probabilistic: post-fire mint seeds re-roll from real entropy, so the acceptance fixture races lernie's word pool [bl-dd3d]
- branch cleanup runs only where nothing leaks: trap speculate-gate's delete, and widen the prune to every branch with no open PR [bl-1ea9]
- N>1 mutating fan: materialize isolated candidate attempts through balls' attempt capability and bind each variant [bl-8746]
- three S6-T1 beats have not run since 2026-08-11 and their first real-substrate execution is unproven [bl-1061]
- freeze project instructions into agent context with visible provenance [bl-aa8b]
- two docs still send run logs to docs/drive-logs/, a directory bl-244f burned [bl-514e]
- narrow-tall windows are an untested size class: the conversation pane lays rows LEFT of its own edge and clips them there, and §11 rule 1 is asserted on one edge of two [bl-7414]
- one ball body with an absolute home path wedges EVERY bl op in the checkout — the store leak gate scans the whole store, not the file the op touched [bl-1007]
- the §8.3 Login roster is reachable from the empty state, before a turn is spent [bl-3b62]
- boundary-complete the inspector reads: the transcript, steps, files, rail and inbox surfaces have no headless spelling — the chats themselves are unreachable by any face but the window (REMOTE.md §9 step 1) [bl-6233]
- a config-kind dispatch error renders a remedy beside the reason, and the picker names the row that failed [bl-dd7f]
- the naming scan enumerates field names, so the same fact under a new name evades it — this has now recurred verbatim [bl-45c7]
- 'inference — a model call is streaming' paints twice on the one conversation surface: the altitude-1 header and the flight strip [bl-3f70]
- the descent graph needs a seat: where V1.3's two edges are drawn now that the gutter is gone [bl-5cf8]
- an explicit prompt gesture: fire inference from the current state — the lernie nudge; a failed first turn re-dispatches in place [bl-9bef]
- the ten brazen provider rows paint twice in the same frame: once in the Login pane and once in the Config pane's provider table [bl-20cb]
- the macos CI job has never been green: 14 tests, two root causes — de-gated by bl-0158, still unfixed [bl-1015]
- seven shapes of a test that proves nothing: land the mechanical checks, because documenting the shapes has already failed [bl-70b8]
- the acceptance fixture's workspace has no config lineage, so every §9.4 picker beat stops at 'cannot read roles:' [bl-a842]
- BLOCKED on lernie bl-22a5 — the retarget gesture: move a live conversation onto the config the picker just wrote [bl-2d19]
- no branch model is written down, so 'one branch' is a habit two agents happened to keep [bl-7066]
- subtract the retired roster walk: AppModel::roster_step, Pick::Step and attention::step are dead outside their own tests [bl-0bfd]
- coverage debt: S2 and S9-S18 are graduated rungs with in-crate tests and ZERO real-substrate drive beats [bl-bb20]
- activity and inbox rows elide the informative tail of a path or agent id and keep the invariant prefix, so every row scans as the same string [bl-3aa1]
- DESIGN 12's module map is missing 23 source files, and 'minted workspace' survives in src prose that 3.1 forbids [bl-9f72]
- the ops trail is 99% drift noise: every derivation pass has been late since 2026-08-12, one 'yog-drift late' row every 15s [bl-4b28]
- typed target binding at fire: pass the project worktree as lernie's working-directory parameter; retire the goal-prose operative channel [bl-6654]
- the picker writes context_window: 200_000 as a declared default even when the roster it just read carries the provider's real number [bl-848f]
- headless config discovery is incomplete: no lineage-file read or provider-model query [bl-dff8]
- a world search that matches nothing renders nothing at all — the frame is byte-identical to never having searched [bl-648a]
- sweep the drive beats for vacuous assertions: empty-variable and generic-string greps pass in runs where the gesture never happened [bl-f16e]
- consume lernie's mint: delete the local wordlist+draw, draw preview and fire through the crate [bl-cd38]
- the Inbox tab's empty state is a bottom-anchored '(no deposits)' that names no paved path [bl-71fc]
- DESIGN §12's shell-glue row is one ~10,000-character line, so any two agents adding a module conflict unconditionally [bl-0012]
- the empty-world masthead splits across two alignment axes: the wordmark is left-aligned while the tagline and name prediction beneath it are centred [bl-fb1c]
- S4-T4 beat defeats itself under load: until_landed retries a gesture that ADDS agents while its predicate demands an exact count [bl-0e44]
- AGENTS.md rule 6 records a lernie pin two releases stale: '=0.0.3' where Cargo.toml has '=0.0.6' [bl-bb09]
- tool roster vs the prompt cache: advertisement becomes durable, the conversation freezes its roster at the root, absence answers at invocation — REMOTE.md §5 rework [bl-bc7c]
- DECISION + destructive migration: git history, refs, tags, author metadata, and the permanent crates.io 0.0.1 artifact [bl-4f96]
- design investigation: thin-client/backend split — one yog backend on the home server, multiple UI clients sharing chats, each client exposing its machine-local tools [bl-b9a2]

## [0.0.2](https://github.com/mudbungie/yog/compare/v0.0.1...v0.0.2) - 2026-08-13

### Changes

- macos gates every release while failing: split it off the CI workflow and correct the README's claim [bl-0158]
- CI has never been green on GitHub runners: five tests assert on the host, not on yog [bl-e492]
- the public tree, at the 2026-08-13 publication audit
