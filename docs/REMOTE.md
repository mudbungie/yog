# yog — The Remote Seat (client/server split)

Status: normative for the split; direction adopted by operator ruling
2026-08-13 (bl-b9a2). §9 is the build sequence and each step lands under its
own ball; steps 1–8 are in the tree, and §9.7 records what step 8 opened and
what it left. `docs/DESIGN.md` remains the
architecture authority for the server; this document governs the wire, the
client, and the trust model. Where the two collide, DESIGN wins until DESIGN is
amended. The same amendment doctrine applies here: prose is replaced, the ball
id is cited, the path to the ruling is not narrated.

---

## 1. The ruling

1. **The file religion is authoritative for the server side.** The server keeps
   every DESIGN invariant (I0–I9): disk is the bus, the world converges over
   files, all durable state lives in the world. The server is the only process
   that touches the world.
2. **The UI operates entirely via RPC.** The window is a pure client of the
   control boundary (DESIGN §8.5). **One method, one channel: even the local,
   single-machine version does the hard split** — the window talks to the
   server over the same wire a remote seat uses. There is no in-process face
   and no file-transport fallback for a seat; a second execution path would be
   a second implementation, which VISION §8 refuses.

   **Executed rather than aspirational, by operator ruling 2026-08-14
   (bl-ae05): the local window is a wire client of localhost.** The real
   socket, the real handshake, the real certificate — everything through the
   front door. The cheaper option §9.7 offered, an in-process *transport* to
   the one `Answerer`, was weighed and declined, so §11's rejection of a second
   in-process face stands unlifted and nothing in-process was added. What the
   ruling costs is §1.4's *absence is the off switch*, and §8 records how that
   is paid: the server's boot performs the same out-of-channel mint the
   operator's own act performs, on the operator's own box, before anything has
   been dialled. Nothing crosses a wire unauthenticated, and yog still links no
   certificate library.

   **Closed to the letter for the window's acts (bl-1747).** The reads crossed
   in bl-ae05/bl-adcb/bl-f297 and the acts in bl-4841/bl-1747; with the last
   four gestures posted, `AppModel::dispatch` — the frame's own way into the
   chokepoint — is deleted, and the only callers of `boundary::dispatch` left
   are the server's own intakes. The residual is on the read side and is scope
   rather than architecture (§9.7): three standing classes, each blocked on
   named work, none on a decision.
3. **The channel is mTLS**, and the wrapper must be strong enough to leave on
   the public internet. Both ends authenticate with certificates. **Its key
   exchange is post-quantum first** *(operator ruling 2026-12-03, bl-75ca)*:
   both ends offer and prefer the hybrid group `X25519MLKEM768` — X25519 and
   ML-KEM-768 together, so traffic recorded today stays closed to a later
   quantum attacker — and fall back to plain X25519 with a peer that has
   nothing newer, because the server and its clients upgrade separately. **Its
   certificates are ML-DSA-87** *(operator ruling 2026-12-31)*, by the rollout
   in §15.5.
4. **Bootstrapping is by offer** *(operator ruling 2026-11-11, §15; this
   clause read "explicitly out-of-channel … no enrollment, pairing, or account
   protocol in the channel, ever" until then)*. A new device is offered by an
   operator-grade seat and claims that offer once, with a key it made itself
   (§15.1); it is seated only when the operator approves it. What stays out of
   channel is the first seat of all — the box's own, which the boot provisions
   (§8) — and `yog wire-certs WIRE_LEAF`, the hand-carried leaf, which remains
   for a box with no route to the registration door (§15.4).
5. **Client registration is per-workspace; the workspace is the trust
   domain — at both ends** *(amended bl-aaec)*. Server-side as always: a
   client registered in one workspace is invisible in another — the corporate
   machine participates in the corporate workspace without seeing the
   personal ones, and vice versa. Client-side the same boundary is now
   material: a box's participation in a workspace held elsewhere is its own
   directory of channel facts (§8.2) — its own mTLS material, its own
   address, its own conversations — so what a box can even *ask about* is
   separated the same way what a server will answer is.
6. **Conversations are aware of registered clients and the tools they
   advertise.** Client presence and tool availability are rendered facts of
   the workspace and enter agent context.
7. **Agents run on the server, in the background**, independent of any client
   connection. Seats attach and detach; the work does not. *(The loop is the
   server's; since bl-0369 the model call a turn makes may be an invocation a
   registered machine serves — §5.7.)*
8. **A client is a client of many servers, and the client-side workspace is
   what names one** *(operator ruling 2026-08-24, bl-aaec)*. The unit of
   participation is the workspace, never the server: a box holds one entry
   per workspace it participates in elsewhere (§8.2), each with its own
   material and its own address — and "the server" is nothing but the address
   an entry names. The loopback server bare `yog` boots is the same shape
   seen from the window's side — one more channel, whose address is learned
   in RAM rather than read from a file (§8) — so the roster a window paints
   spans servers without a client-side "server" object ever existing.

The canonical scene: a home box runs the server and keeps every log; a
phone seat talks to a conversation; the conversation teleoperates a work
laptop through the tools that laptop's client advertises into its workspace.

## 2. Nouns

litany bans "session" (DESIGN §1), and the transport/connection collision is
exactly the reason — the word appears nowhere here. The split's nouns:

| Noun | Definition |
|---|---|
| **box** | A machine. A box is where a process, a disk or a credential *is*; it never names what a connection does. |
| **server** | The yog process a seat dials — a bare `yog`. It holds the world and the workspaces in it, and runs every agent; it is the only process that writes the world (§1). |
| **workspace** | The unit of conversations and the trust domain — one word at both ends of the wire (below). |
| **client** | A machine holding an operator-issued certificate. One certificate = one client identity (its leaf name). A client is a fact about a machine, not a person — v1 has one human. **A certificate carries one of two grades** (§4.2, bl-1dd3): **operator**, which is the whole boundary within its registrations, and **foot**, which is the tool-host gestures and nothing else. This narrows the original sentence here — *"every certificate is operator-grade within its registrations"* — for the foot class only; an operator-grade leaf is unchanged in every respect. |
| **seat** | A client connection acting as an operator face: it asks queries, paints replies, dispatches gestures. (The word already names GUI/headless/line faces in DESIGN §8.5 — a remote seat is the fourth face of the same surface.) A seat is operator-grade by definition: a face that could not ask is not a face. lernie is the seat component; the phone app is another. |
| **tool host** | A client advertising tools into the workspaces it is registered in. One client may be seat and tool host at once (the work laptop usually is) — a machine wearing both roles wears them on **one operator-grade certificate**, because the roles are what a connection does, and the grade is what its leaf may do. |
| **foot** | thrall's role noun, as *seat* is lernie's: the installed component that is only a tool host. |
| **thrall** | The **component** that is only a tool host (§5.4, §12; bl-1dd3): a separately installed foot whose entire wire surface is advertise, wait, complete. It is the noun for the installable; *tool host* stays the noun for the role, and the two are not synonyms — an operator-grade laptop hosting tools is a tool host and not a thrall. |
| **registration** | The durable fact that client C participates in workspace W, on the server that hosts W. Server-side, in the world, a file — the file religion applies; the wire only ever transports the gesture that writes it. |
| **entry** | A workspace, held from the box that participates in it (bl-aaec): a directory under that box's `wire/workspaces/<leaf>/` carrying the channel facts that reach it — the host server's anchors, this box's leaf and key for it, the host's address, and the name the workspace bears there (§8.2). The entry is the client's half of the pair registration is the server's half of — possession, where registration is permission — exactly as a channel needs both a certificate and its issuer's trust. |
| **litany** | By name only: the agent loop yog runs as a subprocess per verb. It is not on the wire and has no role noun. |

Multi-server adds **no noun** (bl-aaec). A workspace is one word at both
ends — the trust domain, the unit of conversations — and "entry" above names
a *spelling* of it, not a second object. The collision that would have minted
one (a client-side workspace that names a server, while a server hosts many
workspaces) dissolves because the client-side unit is the (server, workspace)
participation and never the server: nothing client-side enumerates a server
or holds a fact about one, so there is nothing for a second word to name. Two
entries naming one address are two trust relationships that happen to
terminate at one listener.

**"engine" and "wall" are retired as wire-facing nouns** (bl-3390). This
document once called the yog process "engine" and the machine it ran on
"server" (*"a home server runs the engine"*). The process is the **server**
and the machine is the **box**, so the two words never collide — a role noun
beside a program name, the same shape as seat/lernie and foot/thrall. "wall"
is yog DESIGN §3's word for a workspace's on-disk isolation directory
(`YOG_WALL`): a part of a workspace, server-side, never a workspace and never
a wire word, so this document says *workspace* or *the workspace's directory*.
A role noun earns its place only when several things fill the role (seat:
phone, laptop, desk) or a reader needs the abstraction without the instance
(tool host, against thrall). litany has one filler and no wire presence, so
its name is clearer than any role word.

## 3. The wire is the boundary — and adds nothing to it

The protocol **is** the existing gesture surface: `Act(Action) | Ask(Query)`
in, `Reply` out, in the JSON serialization the codec already defines
exhaustively (`src/boundary/codec.rs`, strict decode, compile-gated). The wire
is a transport for that surface, not a vocabulary. It states exactly one fact
of its own — **the protocol version each end speaks** (bl-a670, below), which
is a fact about the transport's two ends and about nothing the boundary
says — and adds no verb, no field and no envelope:

- **No wire-only verbs.** A capability a client needs and the boundary lacks
  is added to the boundary — every face gains it — never to the wire alone.
  One dispatch surface, N serializations, never two implementations (VISION
  §8).
- **Framing** *(decided and landed, bl-b6fa — `src/wire/frame.rs`)*: **a
  big-endian `u32` byte length, then that many bytes of JSON.** A request is
  one frame; an answer is **N ≥ 1 reply frames followed by a zero-length
  frame**, which is the terminator. Length-delimited rather than newline: a
  reader never scans, so no property of the *encoder* is load-bearing in the
  *framing*; the allocation is bounded before it is made, so a peer on the open
  internet cannot make a reader grow to meet it; and a zero-length frame is not
  a JSON value, so nothing a payload can say collides with the terminator.
  **The streaming form is not a second form.** Every answer is a stream, so a
  follow-class read is the general path with more than one frame in it — no
  flag, no version, no second reader, and nothing to add when the first
  follow-class `Query` lands. (*"No version"* is about the **framing**: a frame
  never says what shape it is. The connection's version preface below is a
  different fact — who is speaking, stated once per connection — and it changes
  nothing about how a frame is read.) That promise was tested and held by bl-73e7's
  `Query::Follow`, the first read whose N is greater than 1: no flag, no
  version, no second reader were added. What the server *did* have to change is
  that `Answerer::answer` hands back a lazy iterator rather than a `Vec` — a
  materialized answer must be finished before its first frame can be written,
  and a read that answers as the world changes never finishes. That is a
  signature, not a protocol.
- **Every connection opens with a version preface** *(decided and landed,
  bl-a670 — `src/wire/hello.rs`)*: **each end writes one frame,
  `{"protocol": <integer>}`, before it reads the peer's.** Both write before
  either reads, so neither waits on the other and there is no ordering rule to
  remember. **The version itself is not restated here.** It lives in the
  **repo-root `PROTOCOL` file** — one line, the integer, in yog and in every
  consumer alike (bl-3e57) — with the changelog of what moved it in
  `src/wire/hello/version.rs` (the exact era, 4 → 18, closed in
  `version/exact.rs`) and the subsections below recording each bump as it was
  taken; this paragraph carried a literal `1` until bl-2410 and was five
  versions stale by then, which is what a second home for one fact does.
  **Since bl-e598 the number is a MAJOR** (§3.2): it moves on a breaking
  change only, and an addition is an edition the corpus ledger stamps.

  **Why a file and not a declaration.** The number is compiled in — yog's
  `build.rs` writes the constant `version.rs` includes, each consumer does the
  same for its vendored copy — so there is still exactly one copy, and no test
  holding two in agreement. What the file buys is an ADDRESS: the two gates
  below are four repositories FETCHING this number out of trees they do not
  build, and a Rust path is not stable under a refactor that a build cannot
  notice. bl-94a5 split `src/wire/hello.rs` into `src/wire/hello/version.rs`
  and left the old path re-exporting; every consumer's gate went on fetching
  the old path, read a `pub use` as *no declaration*, and would have held its
  release forever on the very bump it was waiting for (thrall bl-c618). A
  top-level file with no extension is the one path a module split cannot move,
  and **no gate and no roster in any of the four repositories names a Rust
  path**.

  **Why now, and not before.** Until the four-component split (§12) one crate
  shipped both ends of every connection, so the wire could not skew and a
  version would have been a field nobody could ever disagree about. Four
  separately installed components can skew, and the day yog, lernie, litany and
  thrall are upgraded on their own schedules is the day an unversioned wire
  starts answering an old question with a new meaning.

  **A mismatch is fail-closed, and the refusal names both versions.** No
  version list, no capability probe, no compat shim, no downgrade: the server
  refuses in band on the connection the peer opened — *before* any gesture is
  decoded, so a request of a version this build does not speak is never
  adjudicated — and a seat refuses to its caller as the one `Err(String)` every
  other transport failure already arrives as (§9.7). Both say the same
  sentence, and it names **this end's version, the peer's, and the remedy**.
  **The refusal is the upgrade prompt**, which is the whole reason it must name
  a number an operator can act on rather than a code. Negotiation is the
  mechanism that makes every later version carry every earlier one's shape
  forever, and nobody here is paying for that: an operator who installs both
  ends can upgrade the older one.

  **The refusal is right and its RELEASE WINDOW was the defect** *(bl-bca2)*.
  yog is the only component that mints the number; the seat, the foot and the
  phone each **vendor** a copy of the constant and learn about a bump when the
  server they dial refuses them. So every yog release that raised `PROTOCOL`
  published a suite that could not compose until three other repositories
  caught up: a clean box installing all five published crates on 2026-09-06 got
  server 15, foot 14, seat 13, and **no combination on crates.io composed** —
  the failure landing on the first act of the Settler and the Stranger. The
  same defect had been filed and correctly closed eight times across two
  repositories, each close stale by the next server release, which is what says
  the class is not a re-vendor. **And the skew runs both ways.** While the
  server-first defect was being gated, thrall published 0.0.15 speaking
  PROTOCOL 16 against a newest published yog of 0.0.49 speaking 15 — a
  *consumer* ahead of every server a user can install, composing with nothing,
  by exactly the road the first direction took. A consumer bumping off a stale
  reading is the same defect with the arrow reversed, and the phone's landing
  is the worst of the three because its update offer carries a released APK to
  every device that taps it.

  **The remedy is an ordering rule in two halves, and it touches no shape
  here.** Each half is gated in the repository that can decide it, at the
  release pull request, never at a merge to `main`:

  1. **yog does not publish a bump ahead of its consumers.**
     `.github/workflows/release-automerge.yml` holds a release that raises
     the root `PROTOCOL` file until `mudbungie/thrall`, `mudbungie/lernie` and
     `mudbungie/yog-android` carry the same number in theirs on `main`, and
     comments once naming what lags. A release that moves no wire version is
     unaffected. `scripts/protocol-gate.sh` is the decision.
  2. **A consumer does not publish a bump ahead of the server.** Each
     consumer's own `merge-release-pr` job holds a release whose `PROTOCOL`
     **exceeds** the newest published yog's, read off the root `PROTOCOL` file
     at yog's newest `v<x.y.z>` tag — cut in the same act as the crates.io upload, so that tag *is* the
     published server. Each carries its own `scripts/protocol-gate.sh` (thrall
     bl-635b, lernie bl-52b5, yog-android bl-5b19) and cites this section
     rather than restating the rule. **Strictly greater, not different**: a
     consumer *behind* the published server is direction 1's defect and its
     release is the fix, so holding it would hold the remedy shut.

  **THE ORDERING THE TWO GATES PRODUCE, and the whole of what to remember when
  bumping: the consumers' mains carry the number first, then yog publishes,
  then the consumers publish.** Landing the constant on a `main` is held by
  neither gate — it is what gate 1 waits for. Every hold is recoverable by a
  re-run, and every unreadable input holds rather than publishes.

  Negotiation, a compat window and a version list all stay refused for the
  reason above; what was wrong was the ORDER, which is the only place the skew
  is decidable. So a `PROTOCOL` bump is a four-repository act — and it is
  performed by editing one line of the repo-root `PROTOCOL` file in each, which
  is the number's one home everywhere.

  **A peer that states no version is refused exactly as a peer of the wrong
  one.** An unversioned build (a gesture envelope where a preface belongs), a
  frame that is not an object, and a peer that hung up mid-preface are one
  case, because none of them can be served and three sentences for one outcome
  is three sentences. The pre-version era is diagnosed rather than
  special-cased.

  **It adds nothing to the boundary, and that is not a technicality.** The
  preface rides *beside* the gesture envelope, never inside it, so the frame
  the wire carries is still byte for byte the frame the `gestures/` inbox
  carries and the codec gains no field — the version is a fact about the
  *transport's* two ends, and the disk inbox has only one. It costs no round
  trip either: a seat writes its preface and its request in the same breath and
  confirms the server's on the way to the answer.

  **ALPN was the alternative and it cannot say this.** rustls will refuse a
  handshake whose application protocol does not match, at no cost and with no
  frame — but that refusal is a TLS alert, so neither end learns the other's
  version and an operator reads a transport error where a sentence belongs.
  Naming both versions is the requirement, so the preface is in band.

  **In band means READ, and that costs the server a half-close** (bl-e4c8). A
  refused peer is the one connection the server ends first, and a socket closed
  outright while the peer's bytes are still unread — or written a moment later,
  which is exactly what a seat that sent its request in the same breath as its
  preface does — is answered by the kernel with an RST. **An RST discards what
  the peer already received**, so the refusal sitting in the seat's own buffer
  is dropped unread and the operator gets a transport error rather than the
  upgrade prompt: ALPN's failure, arriving through the door the preface was
  chosen to avoid it by. So the server writes the refusal, sends `close_notify`,
  half-closes, and reads to EOF before letting go — a bound already named by
  §5.1's idle timeout, since a peer that will not hang up is a peer saying
  nothing. Every other connection is closed by the peer, and none of them needs
  this.

  **What bumps it** (as amended by §3.2). A new `Query`, a new `Action`, a
  new reply kind, a new field a reader may ignore and a new word a reader may
  render as unknown are **not** a bump: they are editions, stamped in the
  corpus ledger. The integer moves when the *existing* shape breaks a reader —
  a field removed or re-typed, the framing or the envelope, what a spelling
  already in use is taken to say, or a field the server newly requires on a
  request. Until bl-e598 every wire-visible shape change bumped it, and the
  ledger of that era is the evidence for why it stopped.
- **This document is the protocol authority** (bl-a670, with §12's split). All
  four components implement against REMOTE; **each repo's DESIGN governs only
  its own component.** Where a component doc describes the wire it **cites this
  section rather than restating it** — one fact, one home, because four
  restatements of a protocol drift into four protocols. What a component's own
  DESIGN owns is everything on its side of the socket: yog's world and its
  chokepoints, the seat's window, the server's loop, the thrall's local
  execution corpus.
- **The vocabulary ships as a conformance corpus; an addition to a
  wire-visible shape is an edition the corpus stamps, and a removal or a
  re-type bumps the protocol version** *(decided and landed, bl-32cb —
  `corpus/`, generated by `src/boundary/corpus.rs`; the addition/removal split
  is bl-e598, §3.2)*. Four components
  implement one vocabulary, in more than one language, so the failure mode here
  is not a refusal — it is a quiet miss: a field one end drops and the other
  never notices, on a wire whose strict decode only ever sees what was
  actually written. A shared types crate was weighed and declined: it protects
  only same-language consumers (the android client cannot link it) and couples
  four release cadences for the one consumer it does protect. A corpus protects
  every consumer, because a fixture is data.

  **It is generated from the codec, never authored.** The values are the same
  round-trip surfaces the codec's own tests walk — one populated value per
  spelling, one entry per enum arm, the empty collection beside the populated
  one, the absent option beside the present one — so a fixture a client is
  judged against and a fixture yog proves itself against are one thing. There
  is no second list to keep true, and a spelling added tomorrow with no entry
  leaves its own encode arm uncovered, which yog's coverage floor refuses.

  **The layout**: `corpus/request/<op>.json` and `corpus/reply/<kind>.json`,
  one file per shape, each holding that shape's frames verbatim — byte for
  byte what a frame carries, with no wrapper — and stamped with the major the
  corpus is for. `corpus/shapes.json` is the standing record: per shape, every
  field path with the **edition** at which it appeared, plus the major, its
  `floor`, and what is `deprecated` (§3.2). Keys sorted, one trailing newline,
  nothing derived from a clock or an address: regenerating on an unchanged
  boundary is byte-identical.

  **The rule, and where it is mechanical** (§3.2). A field *gained* is
  stamped the next edition and bumps nothing; a field renamed, re-typed or
  lost, or a spelling in use withdrawn, bumps `PROTOCOL`. What the corpus adds
  is enforcement. A test regenerates and diffs, so a boundary change that
  alters an emitted byte fails until the corpus is regenerated; and because
  regenerating would otherwise erase the evidence, the standing record
  remembers every path each shape spelled, and `make corpus` **refuses** a
  path that vanished or a key that started spelling a second type unless a
  major bump is in flight and, for a loss, the path is in `corpus::DEPRECATED`.
  Both failures name both halves of the remedy. A *new* shape is an addition
  like any other: stamped, and greyable by a seat whose server has not got it.
  (Until bl-e598 the record refused *any* moved signature at or below the
  published version — §9.9, §9.11 — which is the discipline §3.2 closed.)

  **What a client owes it**: decode every frame in both directories into its
  own types, round-trip what it emits — decode then re-encode must return the
  frame exactly — and replay the reply half at every edition from the floor
  up, and under an unknown word, refusing nothing (§3.2's conformance test). A client that only sends requests still decodes the
  request fixtures; that is what catches a field it drops on the way out. A
  shape a client does not implement is still one it must not misread, so
  skipping a fixture is a decision recorded in the client, never a silent pass.

  **Where it comes from**: the yog repository, vendored or read from a
  checkout. There is no published artifact and no endpoint that serves it — the
  corpus travels with the component that generates it, which is the only copy
  that cannot drift from the codec. The consumers are the seat and the android
  app; the foot's surface is small enough that it may consume only the subset
  of shapes it speaks, under the sentence above. `corpus/README.md` carries the
  same contract where a client author will find it.
- **`Reply` gains a decode side.** Today the reply codec is encode-only. The
  client is in-crate (§8), so the hand-codec discipline extends to decode;
  serde derive stays a non-dependency (existing stance, `src/ui_state`).
- **Routing does NOT invert the ask, and that is the ruling** *(decided,
  bl-c907; landed, bl-024b — §5.3)*. §5 has the server route an invocation *down* a
  tool host's live connection, which reads like the one place a server must
  speak first. It is not, and making it one would cost the property this whole
  section exists to keep. **The tool host stays the asker**: it rides a
  follow-class read for its next invocation — the general path with more frames,
  which the framing already carries — and posts each capture back as an ordinary
  act on the same surface. Nothing about the framing, the listener or a client's
  socket posture changes; the server's *work* flows down a stream the client
  asked for.

  The alternative was weighed and refused. A true inversion — the server writing
  a request frame down an established connection — makes the channel
  bidirectional-symmetric: a second reader at both ends, a correlation id
  because two request streams now share one socket, and an `Answerer` **on the
  client**, which is a second dispatch implementation. VISION §8 refuses that,
  and §3's own "one dispatch surface, N serializations" refuses it here. The
  long poll buys the same capability with the readers that already exist.

  What it costs is a held connection and a thread parked on it per tool host,
  which is exactly the case the bullet below leaves open ("when a seat's ask rate
  exceeds human cadence") arriving from the other side: a tool host is not
  polling faster than a human, it is waiting. And it is the **first**
  follow-class read to have a consumer, which §10 named as the gate on minting
  one. The verbs it needs are boundary verbs like any other — a read that drains
  this client's pending invocations, an act that posts a capture — so every face
  gains them and the wire still adds nothing.

  **As built (bl-024b) it is four verbs, not two, and the second pair is the
  reason.** A tool host's two are what this bullet describes: `invocations`, the
  follow-class read, and `complete`, the act. But the *asking* side needed two
  as well — `invoke` and `capture` — because the server's intake is **one
  thread for the whole world** (§8.5's deposit consumer), so a gesture that
  waited for a tool to finish would stop every other deposit converging for as
  long as the tool ran. `invoke` therefore queues and answers a handle at once,
  and the waiting is a poll the *driver* does, in a child process that has
  nothing else to do and is the only party that knows how long its call is
  worth waiting for. The follow-class read blocks a **connection** thread, which
  is a thread per tool host and nothing else's.
- **Cadence: the seat polls, and rides a follow stream for the hot path.** A
  seat asks at human cadence over the standing set; the two surfaces that change
  faster than an operator looks are held reads it makes — a tool host waiting
  for work (`Query::Invocations`, bl-024b) and the streaming transcript tail
  (`Query::Follow`, bl-73e7). Both are asks, so **the server never speaks first**
  and nothing here is a push channel: a push/subscription channel stays
  deliberately deferred (§10, §11), being an optimization of the same surface
  rather than a different one.
- **A lost reply leaves an act IN DOUBT, and the recovery is a read — never a
  resend** *(bl-d1f1)*. A connection that dies between the server completing
  an act and the reply frame landing tells the client nothing about whether
  the effect ran, and nothing on the wire can be added to say it: an act is
  not idempotent (§9.8 — two clicks of Nudge are two nudges), a server-side
  receipt journal could only assert *dispatched*, never *committed* — the
  effect belongs to a subprocess (`bl`, litany), so exactly-once is the effect
  owner's to provide and never the wire's to promise — and a stored reply
  replayed later would violate the receipt discipline (§5.3: a receipt is a
  re-read, never an echo) when the honest answer by then is a fresh read
  anyway. So no idempotency token rides the act envelope and no redelivery
  slot exists for acts: a client whose act earned a transport error instead of
  a reply paints the failure and consults the world, which is the durable
  record (§9.8: the `ops.jsonl` trail, the transcript, the roster — the reads
  are the recovery). **Asks are the opposite case and re-ask freely**: a read
  is answered in place, and asking twice is asking once (§9.7). The one
  deliberate exception is §5.3's invocation leg, at-least-once *by design*
  with the invocation id offered as the dedupe key — and thrall declines even
  that memory and re-runs (its DESIGN §3.8), which is this same ruling read
  from the other side. The disk inbox's cousin of this window is answered
  mechanically — a claim is lock-held, and a dead claimant's gesture earns an
  in-doubt refusal on its durable reply slot at the next server boot (yog
  DESIGN §8.5) — because there a reply slot exists to answer into; the wire
  has none, so here the contract is this bullet, and it moves no wire-visible
  shape: `PROTOCOL` stands.
- **The disk inbox survives for in-world callers.** Agents drive yog through
  the `yog` PATH shim and the `gestures/` deposit inbox — same machine, same
  world, disk is the bus. The wire is for cross-trust-domain callers; the
  inbox is for the world's own residents. One boundary, two intakes, each the
  religion of its domain. (Certificates for every spawned agent would be an
  issuance surface nobody approves, which §1.4 does not grant.) *(Landed, bl-b6fa: the two intakes are
  `yog gesture` and `yog seat`, and they share one argv reader and one
  answering function — `ConsumerCtx::answer` — so the second door opens onto
  the same room and can add no verb.)*

### 3.1 Stopping a turn: the envelope is the gesture, a deposited line is text (bl-1cf4)

Worked once, in full, because a client author was otherwise reverse-engineering
it from the codec: **a client that wants a stop control on an in-flight turn
sends `{"op":"stop","workspace":…,"agent":…,"children":<bool>}`, and nothing
else stops a turn.**

**A slash line never crosses the wire.** `/stop` is the boundary's third
serialization (`src/boundary/line.rs`) and it is read **at the seat**: `yog
gesture '/stop' --ws … --agent …` parses the line against the seat's own
selection and deposits the envelope it encodes to
(`sugar::argv::envelope`). Both server intakes — a `gestures/` file and a wire
frame — meet at `consume::run_value` → `codec::decode`, which reads envelopes
only; a line handed to either is refused (`deposit is not JSON`). A client that
lets a human type `/stop` parses it on its own side, exactly as the argv seat
does, and `boundary::line::{is_command, unescape}` are `pub` for that: a
leading `/` is a command, a leading `//` is the escape that sends one slash.

**A `/stop` sent as `content` is a message, and this is the trap.**
`{"op":"message",…,"content":"/stop"}` decodes to `Action::Message` and spawns
`litany message <ws> <agent> /stop`: the text reaches the model verbatim (§3.3's
rule — a deposit's content is never read for flags) and wakes the very driver
the operator meant to kill. Nothing at either intake inspects `content`.

**Which of the three to send.** All three answer `Reply::Outcome` — the spawned
verb's `exit`/`stdout`/`stderr`, `ok` iff it exited 0.

- `stop` → `litany stop <ws> <agent>`, which cascades over the §2.3 hyphenated
  descent **unconditionally**. `workspace` and `agent` are required. One §4.2
  ops row. Work the conversation already committed is kept.

  **`children` is accepted and ignored** *(bl-6efc)*. It named the
  `--stop-children` flag, and litany's bl-3114 made `stop` walk every
  descendant whether the flag is there or not, leaving the flag parsing and
  changing nothing. yog no longer passes it: passing an inert word is a bet
  that it stays parseable, and the day litany drops it every stop this server
  makes would fail on an unrecognized argument. The FIELD stays on the wire —
  a field lost is a `PROTOCOL` bump (§3), and since bl-bca2 a bump is a
  four-repository act, so retiring it waits for the next one rather than
  costing one of its own. It is optional and decodes `false` when absent; a
  seat that still sends `true` gets exactly what it asked for, because that is
  now what every stop does.
- `interrupt` → `litany stop`, then `litany message`, carrying the same three
  fields `message` does and no `children` flag. The deposit is what restarts
  the conversation (ARCH §2.9: there is no resume verb), so this **replaces**
  the turn rather than ending it. **Two ops rows**, because the halves fail
  independently, and the reply is the *deposit's* outcome. A stop declined
  because nothing was running still deposits, so `interrupt` degrades to a
  plain send — that is the same gesture at zero work, not a case to branch on.
- `message` → `litany message`. No stop at all.

A stopped conversation is not a dead one: it comes to rest `stopped` and the
next deposit starts a driver again. A stop that lands inside a tool window is
settled in band by the pinned litany — one `is_error` `tool_result` per
unanswered `tool_use` — so the branch is left replayable and the deposit
revives it (`src/boundary/interrupt.rs` carries that ruling).

**When to offer the control.** `stoppable` and `stop_children` ride the
conversation reads — every `Reply::Conversations` row and `Reply::Agent`'s
`AgentView` — so a seat never derives the gate (§9.4: a gate that is not
derivable from a row goes on the row). `stoppable` is true iff that
conversation is `live` or `in-flight`, the two states where a driver holds the
executor lock; `stop_children` is true iff some other agent's id extends
`<agent>-` (`src/actions/mod.rs`). **`stop_children` names a consequence, not a
choice** *(bl-6efc)*: the fact it carries is unchanged and still worth a row —
*does stopping this reach further than the conversation I am looking at?* —
but there is no cascade to opt into any more, so a seat renders it as what the
stop will do rather than as a second control beside Stop. The name outlives the
knob until the next `PROTOCOL` bump. A row's `state` is the badge aggregated
over the subtree and is **not** the gate: a quiet root with a working child
reads `live` and has no driver to kill. Firing `stop` anyway is not an error —
it is an `Outcome` with `ok: false` and litany's own words.

**The corpus carries all three request shapes** — `corpus/request/stop.json`,
`interrupt.json`, `message.json` — and `stop`'s fixture is the `children: true`
spelling.

### 3.2 The number is a major, an addition is an edition, a reader grows (bl-e598)

**The ruling** (operator, 2026-09-08): the protocol kept advancing — `PROTOCOL`
went 13 → 18 in one week — and the ask was to get forward-looking and
*stabilize around something rational rather than keep iterating*. The ledger
(`src/wire/hello/version/exact.rs`) is the evidence: of the five bumps in that
week, four carried nothing but additions — an optional `address`, a
`last_seen`, a `tools` window, a `client`, two names, a `held`, two new words —
and the fifth carried one field the server newly required on a request. Each
cost three consumer repositories a re-vendor and, under bl-bca2's hold, a
window in which no published suite composed. brazen's model wire already
lives by the alternative (`specs/canonical-protocol.md` §3.6: *within a `v`
the vocabulary only grows; additions never bump `v`*), and this section
adopts it for the seat wire.

**What the integer says now.** `PROTOCOL` is a **major-compatibility
number**. It moves only on a breaking change — a field removed or re-typed, a
frame's meaning changed under a spelling still in use, a field the server
newly *requires* on a request — and it moved 18 → 19 here, the last bump of
the old kind and the first of the new. Everything above about the preface
stands unchanged: strict equality, fail-closed, both numbers named, no
negotiation. What changed is what a bump is *for*.

**An addition is an edition, and the ledger stamps it.** Every additive change
— a field a reader may ignore, a word a reader may render as unknown, an op, a
reply kind — ships with no bump. `corpus/shapes.json` now stamps **every field
path** with the *edition* at which it appeared: the old integer line
continued, so the stamps 1..18 a consumer already vendors keep their meaning.
The corpus's edition is its newest stamp, computed and never stored. `make
corpus` stamps a gained path with the next edition and refuses a path that
vanished or a key that started spelling a second JSON type unless a major bump
is in flight (`PROTOCOL` above `PROTOCOL_PUBLISHED`) — and, for a loss, unless
the path was deprecated first (below). A new *word* is invisible to the
ledger by design: it is additive, and the reader's catch-all is what makes it
so.

**The floor.** `shapes.json` records `floor`: the edition at which the current
major was cut (18). Every path stamped at or below it is present on every
server speaking this major and a reader may require it, as every reader does
today; every path stamped above it is **optional to read**, because a server
of an older edition does not write it. The floor moves in the one
regeneration that raises `PROTOCOL` and never after, so a field added in the
same unreleased wave as a bump lands post-floor — over-cautious, and safe in
the only direction that matters.

**What a reader owes — the grows-only rule.** Four obligations, and the three
consumers already meet the first structurally (every decoder indexes by key;
none enumerates an object):

1. **An unknown key is ignored.** In the hello, in a reply, in a request the
   server reads.
2. **An absent post-floor key reads as its default**, and the default is *the
   fact before the field existed*. On a request that makes an old server
   ignoring the key and a new server defaulting it one act, which is what lets
   a seat send it without asking first. A field the server *requires* on a
   request is therefore a major, and the one such field taken this week —
   18's `scope`, required rather than defaulting to `call` "so two ends cannot
   disagree about how wide the instruction was" — is under this rule spelled
   optional-defaults-to-`call`: the narrowest reading is the default, and
   *wider* is still the reading nobody reaches by accident.
3. **An unknown word maps to a named catch-all rendered honestly** —
   `Unknown(word)`, painted as *unknown state* with the word beside it —
   never to the nearest known word and never to a refusal of the row it sits
   in. lernie's `Unknown(String)` arms are the model; yog-android's strict
   `pick` on `framing`, `state` and the rest is the reader this rule changes.
4. **The reply `kind` and the request `op` stay strict.** A reader asks only
   what it paints, so an unknown kind arrives only when an existing ask
   started answering differently — a major by definition; and the server
   refuses what it cannot act on, by name, in band, as it always has. *The
   server refuses what it cannot act on; a reader tolerates what it cannot
   render.*

**The conformance test each consumer owes** (the child ball in each
repository carries this contract verbatim: thrall bl-6fcf, lernie bl-aa01,
yog-android bl-93cd). Beside decoding every fixture as
today:

- **Projection replay.** For every reply shape and every edition `e` from
  `floor` to the corpus's edition, delete from each frame every key whose
  stamp exceeds `e` and decode: nothing refuses. That is *replay at every
  recorded edition* with no archive of old fixtures — the stamps are the
  history, and one record projects to any point of it.
- **Word mutation.** For every string-typed path in a reply shape other than
  `kind`, replace the value in one frame with a token no build has heard of
  and decode: nothing refuses. Free text passes trivially; a vocabulary passes
  only through its catch-all.
- **The parity ledger records what the client does not RENDER, never what it
  refuses.** A fixture class that holds valid frames of kinds a seat does not
  paint is a parity fact, not an unreadability; `unreadable` holds malformed
  frames only.

**Capability discovery replaces the bump for the additive class** *(landed,
yog bl-1be7 — `build.rs`, `src/wire/hello.rs`)*. The hello carries one key
beside `protocol`: **`edition`**, the corpus's edition compiled into the
server. `build.rs` reads `corpus/shapes.json` beside the root `PROTOCOL` file
and writes two more constants — `EDITION`, the maximum over every stamp in
every shape's signature (computed there exactly as `Ledger::edition` computes
it, and held equal to it by a unit test on the committed record), and `FLOOR`,
the record's `floor`. Both ends write the key; **a peer that states none is
read as `FLOOR`**, and so is one whose stamp is not a number a `u32` can hold,
because there is no third thing a reader could do with it and the floor is
what every server of this major has already promised. The two numbers are read
off two committed files and declared nowhere, so `corpus/shapes.json` joins
`PROTOCOL` and `build.rs` in the crate's `include` allowlist as its third
build input — the record only, since the fixtures beside it are vendored out
of the repository and nothing in the crate compiles against them.

**`admit` still decides on `protocol` alone**, and that is the point of the
split: an edition can only ever differ *within* an agreed major, so it refuses
nobody. What an admitted peer hands back is its edition, which the listener
keeps on the connection's presence entry (§5) — the map is now one stamp per
live connection rather than a bare refcount, the count being its length —
because that is where a connection's identity already lives and `reply/clients`
is where a seat would one day read it. Nothing answers with it yet.

A seat that vendors the ledger then answers two questions no bump ever
answered: *can this server spell the field this control would send* —
`stamp(shape, key) ≤ server edition`, else grey the control — and *is this
absent field absent because the server cannot say it*, which is rendered as
exactly that rather than as the reassuring default. The three entries that
paid a bump to make an absence loud (8's `wrote`, 15's `tools`, 18's `held`)
wanted precisely this. A seat older than the server needs nothing: it ignores
what it cannot spell.

**The hello is still not a boundary frame**, so the corpus gained nothing and
this is not an edition: §3's preface *"rides beside the gesture envelope"*, and
`shapes.json` records the gesture envelope.

**The release holds stay, and fire only on a major.** Neither gate changes:
each already fires only when the root `PROTOCOL` file moves, and it now moves
rarely and deliberately. A major bump is a **design ball with a migration
note** — every path removed or re-typed, the release its deprecation shipped
in, and what each reader changes — and the ordering above (consumers' mains
first, then yog, then consumers) is its checklist.

**Major 20 (bl-42c7): the `held` keys are removed, with a dated waiver.** The
capability control has two verdicts, pass and refuse; no tool call parks for
an operator answer (DESIGN §8.6, VISION §4.11). Four keys described a parked
call, each stamped at or below the floor of major 19 on a reply still
answered, so their removal is a major by the rule above and `PROTOCOL` moves
19 → 20. The corpus's `floor` moves to 33, the edition the major was cut at.

The migration note:

| Path | What it was | What a reader changes |
|---|---|---|
| `reply/agent/held` | the parked invocation on the agent row (`tool_use`, `tool`, `reason`) | stop reading it; delete the held state |
| `reply/attention/rows/[]/held` | the same object on a queue row | stop reading it; a row has nothing to answer |
| `reply/acknowledged/rows/[]/held` | the same object on the acknowledgement's rows | stop reading it |
| `reply/follow/tools/[]/held` | the control's reason on a tool-window entry | stop reading it; an entry is an opening or a closing |

Retired at edition 33 in the same change, no major needed: the op
`request/answer`, the reply kind `reply/answered` only it earned, and three
post-floor keys — `held/scopes` on the two queue replies and
`reply/prices/released`. Two **words** leave their vocabularies with them:
the signal `held` (queue rows' `signals`) and the mark `held` (the agent
row's `marks`); a reader that knew them drops a dead arm and one that did
not reads nothing new.

**The waiver** (owner's ruling, 2026-12-07). The window rule below — listed
in `corpus::DEPRECATED` in a published release, then three releases — is
**waived for exactly the four `held` paths in the table above**, and for
nothing else. The reason: every consumer already reads each of them as
optional, so no reader of 19 is broken by their absence beyond what the major
itself declares, and the feature they describe no longer exists, so a
deprecation window would publish three releases of a key no server can
populate. The rule stands unweakened for every other path; a later removal
that wants the same treatment needs its own dated ruling, scoped the same
way.

**The window rule.** A field or a shape is removed only at a major, only after
being listed in `corpus::DEPRECATED` — rendered into `shapes.json` as
`deprecated`, where a consumer reads it — in a **published** yog release, and
**never within three yog releases** of that listing shipping. The ledger
enforces the first two mechanically (a vanished path not listed is refused
even across a bump); the third is the bump ball's checklist, checked against
the tags.

**A retirement is the one loss that is not a major** *(bl-7a14, §15.4)*.
Three kinds of path may vanish with no bump and no deprecation window, because
no reader of this major can be broken by their absence:

- **a request op** — the server refuses what it cannot act on, by name, in
  band (rule 4), so a seat that still sends it hears exactly what a seat
  sending a new op to an old server hears;
- **the reply kind only that op earned** — no ask produces it any more;
- **a key stamped above the floor** — every reader already reads its absence
  as its default (rule 2), because a server of an older edition never wrote
  it.

A pre-floor key of a reply still answered is none of these and stays a major.
The ledger takes the author's word for which it is: a path listed in
`corpus::RETIRED` may vanish, and `shapes.json` keeps the entry under
`retired` **stamped with the edition it went at**, so the edition moves and a
seat that vendors the record reads *a server at or above this edition no
longer speaks it* — the same comparison that greys a control the server
cannot yet spell. The first three are edition 27: `request/enroll`,
`reply/enrolled`, and `reply/doctor`'s `rendezvous` object.

**What this does not solve, named.** A meaning that changes under an
unchanged spelling (5's `oid`, 10's follow-class `attention`) is as invisible
to the ledger as it always was and is a major by rule, caught by the author.
A new request-side *word* the server has not heard of cannot be greyed — the
seat sends it and renders the in-band refusal, which names it. Editions are
stamped per regeneration rather than per wave, so two lanes in one wave take
two numbers; harmless, since an edition holds no release. And
`PROTOCOL_PUBLISHED` keeps its residual (§9.11 amended), read far more rarely
now that a gain never consults it.

**Rejected.** Negotiation and a version list, for §3's standing reason. A
per-shape `since` map in the hello — 124 numbers per connection to say what
one integer plus the ledger the seat already vendors says. The crate version
as the edition clock — unknowable at generation time, since release-plz bumps
it after. Resetting `PROTOCOL` to 1 at the transition — the consumers'
strictly-greater gates and `PROTOCOL_PUBLISHED` read one monotonic line, and
19 costs nothing. And leaving the number at 18 with a new meaning — the hold
on 19 is what guarantees no server of the new discipline meets a reader of
the old.


### 3.3 Busy means queue (bl-d9ad)

**Nothing is refused because something is working. Busy means queue.** A
refusal says a thing is *not there* or *not allowed* — an unknown name, a
machine that is asleep or gone, a certificate that may not say this, a request
that does not parse. It never says *come back later*: whoever is busy keeps
the ask, and takes it up when the work in front of it ends. This is the one
place the rule is stated; every other section that meets a busy party cites it
(operator, 2026-11-21: *sending a message should always queue the message,
which is ingested at next turn; we should never reject just because the server
is doing work*).

**One path: everything goes to the queue first** (operator, 2026-11-21: *you
always hit the queue first; when there's nothing happening, that immediately
dequeues, but you always go to queue; one code path*). There is no *idle — do
it directly* beside *busy — queue it*. An ask or a message is enqueued,
always; a target with nothing in front of it dequeues at once. Idle is the
general path with an empty queue, never a case of its own — so nothing can
behave one way when tested idle and another when met busy.

- **A message** is written to the agent's inbox whether or not a driver is
  running; only then is the driver's lock probed, and an idle agent is
  started *to drain the inbox*. No message is handed to a driver any other
  way.
- **A read or a call aimed at a machine** is posted to that machine's mailbox
  whether it is parked or working; a parked foot's read hands it over within
  one look, and a pushing host's open read (§5.8) is written it the moment it
  is posted, working or not. The server never runs anything on a machine except through its
  mailbox. What differs for a machine already working is only how long the
  *asker* waits before answering with what is known — never where the ask
  goes.

What it means at each place a seat or a driver meets a party that is working:

- **A message to a conversation mid-turn is accepted and queued.** The
  `message` act writes it to that agent's inbox and answers `ok`; the running
  driver ingests it at its next step boundary — after the current step's tool
  results commit, before the next model call. Nothing on that path asks
  whether a turn is running, a routed tool is in flight, a sign-in is live or
  the conversation's machine is busy. (litany's inbox is the queue; §3.1.)
- **A read aimed at a busy machine is queued behind its job** (§5.7, *A busy
  machine stays in sight*): one ask per read, deposited in that machine's
  mailbox and handed over at its next read, its answer kept for whoever asks.
  That is a serial host's case; a pushing host (§5.8) is never busy, so the
  read is pushed at once and runs beside the job.
- **A model call or a tool call routed to a busy machine waits for it**
  (§5.3, §5.7). The driver's patience measures a machine that has gone
  quiet, not one that is working: it does not run while that machine spoke
  to this server within the last thirty seconds.
- **`invoke` queues** and never asks whether its machine is connected (§5).
- **A second `login` replaces the first; `stop`, `nudge`, a role or config
  write, and starting another conversation** look at no running work at all.

**How a machine is known to be working** — the one predicate, three facts the
server already holds: it is parked on its read, or the mailbox holds a job
handed to it that is still believed alive (§5.7), or it spoke within thirty
seconds (§5.1's `last_seen`). The third closes the instant between a foot's
last post and its next read, and is the only one a driver, which holds no
mailbox, can read. **It is a serial host's predicate** (§5.8): a machine whose
host holds a pushing read takes work while it works, so the mailbox never
reads it as busy, and the first fact — parked — is true for as long as it is
up.

**What is still refused while something runs, and why it is not this rule.**

- **Deleting a workspace or an agent with a live conversation** is refused,
  naming them: *stop them first*. A delete is irreversible and a turn in
  flight would be writing into what it removes; queueing a deletion behind a
  turn would destroy the turn's result the moment it landed. It is *not
  allowed*, and the remedy is in the sentence.
- **A second serial `invocations` read under one certificate** (§5.1) is two
  processes claiming one machine, not one machine being busy. (A pushing
  read is not refused: it takes the slot and the read it replaced is told,
  §5.8.)
- **A second server on one world**, and **a ninth certificate-less
  connection at the registration door** (§15.2), are capacity and identity,
  not work in progress.

**What the wire cannot yet say.** A read that is queued and has no earlier
answer has no `ok` reply meaning *queued*: `reply/models` is a list, and an
empty one would read as *this provider has no models*. Until an optional key
says it (an edition, not built here), that one answer is carried by the
reply's sentence — *queued, not refused* — in the envelope a refusal uses. It
is a state said in the only words the wire has, and a seat that asks again is
answered. It is reached only through a serial host: a serial foot runs one
call at a time (§5.7, *What this does not solve*) and queued work waits for
the job in front of it, where a pushing host (§5.8) runs every job at once.


## 4. Identity, authentication, authorization

- **mTLS both ways.** The operator runs a private CA out-of-channel and
  issues the server certificate and every client certificate. Presentation of
  a valid client certificate is the entire authentication story: no
  passwords, tokens, or accounts in-channel, and therefore nothing in-channel
  to phish, rotate, or leak. An unauthenticated connection gets a TLS refusal,
  not a yog reply — the surface exposed to the open internet is the TLS
  handshake and nothing behind it.
- **Authorization is registration.** A connection may see and gesture into
  exactly the workspaces its client identity is registered in. Everything
  else is not "forbidden" — it is **absent**: enumeration replies simply do
  not contain unregistered workspaces, the same shape as a workspace that
  does not exist. Scope errors that confirm existence are a disclosure.
- **A client registered in NO workspace is told so** *(amended bl-2a84)*, and
  that is not an exception to the rule above — it is the one fact the rule was
  never about. Absence keeps a caller from mapping *other* clients' workspaces;
  a caller's own registration is a fact about the caller, and saying it names
  nothing the server holds. Unsaid, it arrives as `{"kind":"workspaces",
  "ok":true,"rows":[]}`, which is byte-for-byte a server that holds nothing at
  all — so a first-time operator cannot tell a missing registration from a broken
  server, and the two failures that cost the most in round 1 (a seat given the
  server's own leaf, a foot given a `WIRE_LEAF` one) both landed exactly there.
  The refusal names the client and the act that seats it (the registration
  file, §8.4's note). **Two gestures pass
  anyway**: one that FOUNDS a workspace, because §4 auto-registers a creator
  and refusing it would leave a client that can never become a registered one
  over the wire; and the machine-addressed set (the three a foot may say),
  which is addressed to a client rather than into a workspace and is gated
  where each lands — §5.1's advertisement carries its own sentence.
- **Unscoped gestures.** Reads enumerate the registered set. A workspace
  created over the wire auto-registers its creating client. The first
  registration on a fresh server is out-of-channel like the certificates: the
  operator writes the registration file on the box. (A special "first client"
  flow would be the bootstrap-in-channel §1.4 forbids; the general path with
  an operator-seeded file dissolves it.)
- **Revocation** is deletion: remove the registration (per-workspace) or
  distrust the certificate at the CA (per-client). A lost phone costs a
  certificate, never data — the client holds nothing durable (§6).

### 4.1 The registry, as landed (bl-8bbc)

**A registration is a file, and its existence is the fact.**

```text
<yog-state-root>/clients/<client>/workspaces/<name>   one empty file per registration
```

Registering writes the file, **revocation deletes it**, and the registered set
is the directory listing — nothing stored that the path already says. It sits
at yog's own state root beside `ui.json`, not under `wire/`: `wire/` holds what
yog can never mint (§8) and this holds what only yog ever writes. The operator's
bootstrap is therefore `mkdir -p` and `touch`, which is the same out-of-channel
act §1.4 already requires for the certificates.

**No gesture manages registrations, and none was added.** §3's ban is absolute
— a capability that exists on the wire and nowhere else is forbidden — and the
whole management surface here is the operator's own file acts, which are the
same out-of-channel acts §1.4 already requires. Seating a *second* client in a
workspace is one `touch`; de-scoping one is one `rm`. The read side is §5's
client-management tool, and that belongs to step 7 with the advertisements it
lists. Minting a boundary verb before that step would be a verb with one caller
and no face.

**The identity is the certificate's subject common name** (§2), read off the
presented leaf by a structural DER walk — yog links no certificate library.
A fingerprint would have been cheaper and wrong twice over: unreadable in a
`clients/` listing, and changed by a renewal, silently de-scoping every
registration the operator wrote. `local` is **reserved** for the
**certificate-less in-world callers** (§3) — the `gestures/` deposit inbox and
`yog gesture` — which hold no certificate but still name a directory; a
certificate claiming it is refused on the same rule that refuses `.` and `..`,
so the reservation is one rule and not three special cases.

**The window is no longer among them** (bl-ae05). §1.2's ruling gives it a leaf
of its own, `yog-window` (`registry::WINDOW` — one const, spent by the mint that
puts the name on the certificate and by the seating that writes its
registrations), so it is identified exactly as a phone seat is: by the common
name on the certificate it presented. It is scoped like any client, it appears
in its own workspaces' rosters, and its registrations key on that leaf. The
reservation narrowed rather than dissolving, because the deposit inbox and
`yog gesture` still hold no certificate and still must not be scoped — each
intake the religion of its domain.

**Seating the box's own leaves is the server's own act, and it is the general
path** *(amended bl-bd48, bl-0fbc; the window's own asker went with the window
at bl-7942)*. §4 already has the first registration on a fresh server performed
out-of-channel by the operator; this is that act, performed by the server for
the clients this box *minted for itself*. **A workspace this box founds is
registered to every leaf under `SEATS`** — `yog-client` and `yog-window`, the
two client identities `wire-certs` writes into this box's own `wire/` and
carries nowhere — at the moment it is founded, whichever intake founded it.

What that closes is the whole of a headless install. §4 auto-registers *the
creating client*, and the creator of everything made on the server's own box is
the reserved in-world identity (`yog gesture`, the `gestures/` inbox), which
holds no certificate and is registered nowhere — so `yog gesture --ws ops
'/prepare'`, the act the README teaches, founded a workspace every seat then
answered `unknown workspace` for. The name is global (§9.6), so it was spent on
something nothing could reach, rename or delete, and no gesture repaired it:
no gesture seats a leaf that already exists (§8.4's note).

Three properties, each load-bearing:

- **Founding only, never joining.** Revocation is deleting the file, so a
  gesture that merely *names* a standing workspace seats nothing — otherwise
  the operator's `rm` would be undone by the next `/prepare`. The question
  asked is whether the name was addressable before the gesture ran.
- **This box's own leaves, and no others.** Registering every client that
  exists would hand a foot on another machine a workspace nobody seated it
  in. §1.5's separation argument is about a leaf *carried to another box*, and
  the `client` and `window` leaves are the one class that is not: they are the
  seats of the box that holds the CA.
- **Present-only.** A role whose leaf is not on disk is registered for nothing,
  so a registration never names a certificate that does not exist.

**Scoping is one filter, not twenty checks.** The server narrows the published
derivation (`Snapshot::scoped`) to the client's registered workspaces before
anything runs, at the same chokepoint §8's name resolution already stands at.
That is what makes absence *structural*: the roster maps the narrowed set, and
`ws_path` resolves over it, so an unregistered name earns the resolver's own
`unknown workspace "x"` — the identical bytes a name nobody ever founded earns.
There is no scope branch to write, so there is no scope error to leak. The
narrowing is exactly the workspace-keyed facts, because §1.5 makes the workspace
the whole trust domain and §11 keeps finer policy rejected.

**Auto-registration needs no create-detection.** Under scope a gesture can name
only a workspace the client is registered in — or one it just founded, which is
the single case the resolver could not resolve and the raise founded anyway. So
a *successful* answer naming a workspace outside the scope is, by construction,
a creation, and seating the client in it is the general path rather than a
branch.

**The raise, and what it costs.** `Action::Prepare` names a workspace that need
not exist: the resolution falls back to `<names-root>/<name>` (§3.1) and
`Step::EnsureWorkspace` founds it — which is what the window has always done by
handing `prepare` a path directly, and what no other seat could do while the
resolution refused every name the enumeration lacked. It can **found or resume**,
never join: a directory already at that path that IS a workspace (§3.1 — it
holds `repo.git`) refuses with the resolver's own sentence, so a create is
never a way into a workspace the scope hides.

**Since bl-6c9e that refusal is about SCOPE and nothing else.** The enumeration
the resolution reads is now the live one (§8), so "exists but is not in my set"
no longer includes *the workspace this very caller founded a millisecond ago* — the
case that made a second `Prepare` refuse, and made every non-`Prepare` gesture
naming the newborn refuse with it, since no raise fallback covers a gesture that
founds nothing. What the guard still catches is another client's workspace hidden
by scope — and only that, since bl-c9d2: a directory that is not a §3.1
workspace at all is a birth that died between making the directory and making
the marker, enumerated by no root and inside nobody's scope, and refusing it
wedged the name forever behind an addressing sentence. The raise resolves past
it and the idempotent ensure's own `litany new` decides — finishing the dead
birth, or refusing in litany's own words with a logged ops row.

That refusal is the one place existence is observable to a scoped client, and
the ruling is that this is acceptable and bounded: **a namespace with creation
*by name* cannot also make a name's availability unknowable**, and §4 chose
creation. What a collision reveals is that a name is taken. It reveals no
workspace's contents, conversations, clients or registrations — everything §4
makes absent stays absent.

### 4.2 The two grades, and the foot (bl-1dd3)

**A certificate carries a grade, and there are exactly two.**

- **Operator grade** — the whole boundary, within the registrations §4 already
  scopes. This is every certificate issued before the split and every seat
  after it; nothing about it changes.
- **Foot grade** — the tool-host gestures and **nothing else**: `advertise`
  (§5.1), `invocations` and `complete` (§5.3). No other `Query`, no other
  `Action`.

**"No ask, no act" is the sentence, and the three verbs above are not the
exception to it — they are what it is measured against.** A foot cannot ask
*about the world*: not the workspaces, not the board, not the trail, not a
transcript. It cannot act *on the world*: no message, no start, no stop, no
ball, no config. What it may do is answer for the machine it is: state what
this box can run, wait for work addressed to it, and hand back what happened.
Note which of §5.3's four verbs is absent — `invoke`, the asking side's. A foot
is invoked; it never invokes.

**The set is what a foot may say, not what it may be told** (bl-0369). A foot
whose box advertises `bz` and is named in a role is handed whole model requests
and authors the model's output; §5.7 states that reach plainly. The grade is
unchanged — the same three verbs — and the trust is granted by the role's
config, not by the leaf.

**The grade is on the leaf, not in a registration and not in a config.** It is
issued out of channel with the certificate, by the operator's own CA, on the
same act §1.4 already requires — so making a foot into an operator is minting
a new certificate, which is exactly the friction that ruling wants. A
registration field would be a second authority for one fact and would let a
gesture over the wire widen the sender; a config file would put it on the box
being trusted.

**The spelling is the subject's organizational unit, read by the walk that
already reads the common name** (`registry::leaf`): `CN=<client>, OU=foot` is a
foot, and a subject with no `OU=foot` is operator grade. Two reasons, and the
second is the one that decides it. A custom X.509 extension or an EKU OID would
be the textbook home for a capability bit, but it needs an `openssl` config
stanza in the §8 mint recipe *and* an extension parser yog does not have, where
the OU is one more attribute in a subject the DER walk opens anyway. And
**default-operator, not default-foot**: a certificate minted before this
existed, or by a recipe that has not learned the flag, must keep working
exactly as it did — a silently demoted seat would be an outage with no sentence
attached, while a silently promoted foot cannot happen, because promotion
requires the operator's CA to have written the word.

**Enforcement is one raise at the chokepoint, and it is landed** (bl-7ff3),
where the client identity is
already spent for scoping (§9.6): the same `answer_as` that filters what a
caller sees refuses what a foot may say, **in band and naming the grade**. Not
absent-shaped, and that is deliberate — §4's absence rule exists so a scoped
caller cannot map what it is not registered in, and a foot asking for the board
learns nothing about the world from being told it is a foot. It made a category
error and the sentence is worth more than the silence, exactly as §5.1 rules
for an intake carrying no client identity.

**Three parts, as built.** The DER walk that reads the common name
(`registry::leaf`) reads the organizational units of the same subject and
answers a `Grade` rather than an `Option` — a leaf that says nothing is
operator grade, which is default-operator made total rather than defaulted.
What a connection carries into the boundary is therefore a `Peer` — the
identity and the grade, read off one certificate per request — and **not** a
field on the client identity itself, which keys the presence map, the mailbox
and every registration on disk: folding a second fact in would make a peer that
connected under one grade a different key from the same client read off the
`clients/` listing. The mint writes the word (`src/wire/provision.rs`, the one
`openssl` recipe): `WIRE_FOOT=1` beside `WIRE_LEAF=<common-name>` on `yog
wire-certs` puts `OU=foot` in the subject, and it is presence-shaped like
`FORCE` precisely so there is no word to mistype into a demotion. And the raise
sits in `answer_as` ahead of the dispatch and ahead of the create's
auto-registration, so a refused gesture founds nothing and seats nothing; the
follow lane needs no second refusal path, because a follow-class read is not in
the foot set, so the lane answers no stream and the fall-through `answer_as`
already there words the sentence.

**This is not the per-verb ACL §11 rejects, and the difference is not a
quibble.** The grade is **binary, closed, and in the code**: two values, one
fixed set of gestures each, no table, no configuration, nothing an operator
writes per verb or per tool and nothing that grows a row when a verb is added.
A new `Action` is operator-only by construction — the foot set is enumerated,
not subtracted from. §11's rejection is of a *policy layer*, and a policy layer
is the thing with a place to put a rule; this has none. §11's entry stands
unamended.

**The offer is the proof of that construction, and it cost no row** (§15.1;
first proved by the retired `enroll`, bl-f4e3). `approve` seats a registration
for a certificate the server just signed — the most privileged thing on the
surface — and nothing about the grade was
touched to keep a foot out of it. An act is not among the foot's enumerated
three, so `answer_as` refuses it in band, naming the grade, ahead of the
dispatch and ahead of the create's auto-registration; the executor writes no
check of its own, because a second authority for one fact is the one that
drifts. The inverse is worth stating too: an act a foot *may* say would have to
be added to that enumeration by hand, which is what makes the set closed rather
than default-open.

**What it closes.** §9.6 states a residual plainly: *"a client registered in
one workspace still reads the trail of every workspace"*. For a foot that is no
longer true, because a foot reads nothing at all — and a foot is the class most
likely to run on a box the operator trusts least (a build machine, a phone, a
box in someone else's house). The residual stands for operator-grade clients,
where it is the same ruling it always was.

## 5. Tools follow the client

- **Advertisement is durable; presence is live.** (Amended by bl-bc7c; the
  original ruled advertisements connection-scoped RAM, which put a
  connectivity-rate fact inside the model's cached context prefix.) A tool
  host presents its tool set — name, description, input schema — when it
  connects; the server writes it into the client's registration (world, file)
  when it differs from what is stored. **Presence** — connected right now —
  is connection-scoped RAM. Two facts because two rates of change: a tool set
  changes when the operator reconfigures a machine; presence changes with
  every network blip.
- **Context is structurally append-only, so client facts are point-in-time.**
  The model's stable prefix carries exactly one client-facing surface: a
  **client-management tool**. Its operations: `list` — the workspace's
  registered clients and which are live, now; `get` — one client's detail and
  the tools it advertises. Every reply is a dated observation appended to
  context, free to go stale, never a prefix mutation — a presence flap
  cannot touch what the model already read, and the prompt cache (keyed on
  the prefix) survives every blip.
- **Loading is the agent's own point-in-time act.** From a `get`, the agent
  loads a client's tools; loaded definitions are callable from that turn on.
  Whether the driver re-declares them in the tool block (one deliberate,
  paid prefix rebuild at a moment the agent chose) or carries them
  append-only was left to the litany seam; the invariant
  is that nothing but an explicit load ever changes the tool surface.
  **Settled by bl-c907 (§5.2): re-declared.** The set is a durable document the
  injection reads at every assembly, so the rebuild happens once, at the step
  after the load, and the agent chose it.
- **Locality rides in the name, and there is no second place to say it**
  (bl-71d0). A loaded tool is a **host-bound instance**: the name the model
  chooses already states which machine will run it. Two consequences follow and
  both are the point. Schemas stay **per host** and provider-validated at
  emission — there is no shared `host` argument for the model to fill in and get
  wrong, and no union of every host's schema under one name, which is what a
  name that did not carry its host would force. And no call has an *implicit*
  location: a model that can name a tool can say where it runs, before anything
  is routed. The spelling is §5.2's `<client>_<tool>`, unconditionally; the
  joiner is an underscore rather than a colon because the providers' tool-name
  grammars refuse a colon, and it is the qualification, not the punctuation,
  that is the rule. This is a naming discipline over the load mechanism §5.2
  landed (`list`/`get`/`load` on the one client-management tool), not a new
  surface — nothing here adds a verb, a field or a document.
- **A tool executes where its subject lives** — the subject-locality invariant
  (bl-71d0). A workspace-relative tool follows the worktree it reads; a tool
  about a box follows that box. **"Local" is not a privileged default**: the
  machine the server happens to run on is simply the host that holds the
  subject in the ordinary case, and when it does not hold the subject it is not
  the executor. This is what makes the qualification above honest rather than
  decorative — the name states the host because the *subject* already chose the
  host, and a routing decision that disagreed with the subject would be
  executing somewhere the answer does not exist.
- **The environment is the executing end's own** (bl-71d0). An invocation
  carries its subject's location; everything else — `PATH`, the substrate's
  home, the state root, the credentials — comes from the machine that runs it.
  The server's composed world fold (DESIGN §16.2: `LITANY_HOME`,
  `XDG_STATE_HOME` and the rest of the nested world) is **never shipped across
  the wire.** It names paths that exist on the server and nowhere else, so an
  env that crossed would at best be inert and at worst point a remote process at
  a directory of the same name on the wrong box; and a server that folded env
  into another operator's machine would be administering a box it does not own.
  Substrate access therefore reaches an agent as a **tool the executing end
  advertises** (§12's thrall) or as a server act, never as ambient inherited
  env. As the tree stands the executing end already supplies its own
  environment, and the subject location is the host config's own
  `cwd` (§5.2) for every cwd-less invocation. **Carrying the location on the
  *invocation* — the half this bullet said the thrall move owed — landed with
  bl-77be's worktree lane** (§5.4): an `invoke` may carry the conversation's
  resolved working directory, and the far end honours it only for an entry its
  own operator marked `subject_cwd` (§5.2's document; thrall's DESIGN §3.4).
- **No broadcast** (bl-71d0). The invocation shape names one addressee and takes
  no hosts list, in the wire verb (§5.3's `invoke`) and in the loaded name
  alike. One adjudication decision must stand for exactly one execution on one
  machine, and a list would make it stand for N on N — with one refusal, one
  deadline and one capture to describe all of them. If fan-out ever becomes hot
  it is a distinct tool that makes sub-calls, with its own name, its own schema
  and its own trip through the chokepoint, never an overload of `invoke`.
- **Use is attempt.** A loaded tool, when called, is attempted: routed to
  the client, and refused in band when it cannot be — an error tool result is
  an appended message the model reacts to, never a prefix change. The same
  path corrects staleness: a client refuses a tool it no longer carries.

  **Presence is NOT the routing predicate, and that is bl-024b's amendment.**
  This bullet used to say *"routed to the client if it is live"*. It cannot be:
  a tool host dials per ask (§10) and holds a connection only while it is
  *waiting*, so it is absent for the whole time it is executing something — and
  a presence test would therefore refuse the second call of a busy host, which
  is the one host that is certainly there. The queue is the predicate instead:
  an invocation waits in the client's mailbox, and what makes a vanished client
  visible is the **caller's own deadline**, in band, never a hang. What *is*
  checked at the invoke is the staleness correction above — that the named
  machine advertises the named tool right now. (A host that pushes, §5.8,
  holds its read open and is present throughout; the predicate is still the
  queue, so nothing here changes for it.)
- The workspace surface renders its registered clients — present or absent —
  and each one's advertised tools, live: the seat sees the flap; the model's
  prefix does not.
- **Invocation path — one pipeline, and there is no second one** (amended by
  bl-fe61 under §12's front-door invariant; it used to route *designated* tools
  this way and execute the rest in the driver). **Every** tool call the agent
  makes takes the same road: it hits the server's injection seam →
  server-side adjudication (`yog tool-control`, unchanged, fails closed) →
  the driver queues the invocation in that client's server-side mailbox → the
  thrall, waiting on its follow-class read, is handed it → it executes on its
  own box → it posts the capture back as an ordinary act →
  the driver's poll collects it. A routed invocation carries a deadline; a
  vanished client is a visible refusal, not a hang. **Nothing in that path is
  the server speaking first** (§3).

  **The server's driver keeps no local executor.** Not a fallback, not a
  fast path for the co-located case, not a residual for tools nobody routed —
  adjudicate → mailbox → execute → capture is the whole of it. A driver that
  could still run a binary itself would be a second pipeline with its own
  adjudication story, its own capture shape and its own containment claim, and
  the one an operator hit would depend on which tools happened to be
  designated. The server does not care where execution happens: it emits the
  invocation and waits on the capture.

  **So a server with zero registered thralls refuses every tool call, in band.**
  That is §12's ship-inert posture working, not an error state and not a
  degraded mode: with nowhere to route, use-is-attempt gives the model an error
  tool result it reacts to, exactly as it does for a tool a client no longer
  carries. Registering a thrall — the local one included — is the explicit
  operator act that makes execution possible at all.

  **Six names reach that router and are not tool calls on a machine at all**
  (bl-dfce widened by bl-77be): the compactor's procedure pair and the four
  conversation-subject worker grants (`dispatch`, `message`, `load_skill`,
  `cd`), which yog answers itself as **server acts** rather than routing
  anywhere. The road above is the road every call *on a machine* takes, and
  that is the whole of what "the same road" ever claimed; §5.4 records the
  ruling, the name-by-name subject audit and how the acts are performed. A
  server with no thrall therefore still compacts, dispatches subagents,
  messages, loads skills and moves its agents' working directories — and the
  worktree names (`bash`, `read_file`, `apply_patch`) take §5.4's worktree
  lane to the workspace's one consenting thrall.
- **Honesty about containment:** execution happens on a machine the
  adjudicator cannot inspect. Adjudication judges the invocation exactly as
  today; any containment beyond that is whatever the client enforces locally,
  and the design must not claim otherwise. **The same honesty runs the other
  way at the lane's last rung** (§5.4, bl-68ca): where no machine consents and
  the tool falls back to litany's own front door, it runs as the server's
  user on the server's disk — so a conversation in one workspace can *read*
  another workspace's goals, transcripts and worktrees, and DESIGN §16.2 says
  so in words. Filesystem confinement between workspaces is not claimed at that
  rung; the foot is where confinement lives, which is why registering one is the
  answer rather than a stricter classifier.
- **The driver-side seam was a litany ask, and it landed.** litany's driver
  executes tools; routing a designated tool to a remote executor needed an
  upstream seam. It is lernie 0.0.9's `Fx::tool_injection` (its
  `docs/DESIGN_TOOL_INJECTION.md`): **one** object carrying both halves — the
  definitions prompt assembly and the grant gate read, and the router the
  executor consults ahead of binary resolution — so a tool declared and not
  permitted, or permitted and not declared, is unrepresentable. An injected
  name outranks an elected one, the per-invocation disk record stays the
  executor's, and adjudication is untouched. yog owns the registry, the
  advertisement, the routing and the adjudication chokepoint; §5.2 is what it
  filled the seam with. **The seam's scope is what bl-fe61 inverts**, and only
  its scope: the same object, the same two halves, the same rule that an
  injected name outranks an elected one — but the router is consulted for every
  call rather than ahead of a binary resolution that no longer stands behind
  it. Deleting the executor is the server's half of that ball and landed in the
  server's own repo; this document is what it implemented against. **The pin
  that makes it load-bearing here is bl-dfce's**, which is also where the
  question the inversion raised — where the compactor's procedure pair belongs —
  is answered (§5.4).

### 5.1 The advertisement, as landed (bl-4e08)

**The gesture is a boundary verb, and the wire adds nothing** (§3). `advertise`
carries one field, `tools`, an array whose element is exactly three facts:

```json
{"op": "advertise", "tools": [
  {"name": "Bash", "description": "run a command",
   "input_schema": {"type": "object", "properties": {"command": {"type": "string"}}}}
]}
```

- **`name` is a single path component.** It is the handle the later load act
  addresses one tool by, and a name carrying a separator is a name that
  addresses a filesystem.
- **`description` is one string**, the tool host's own words.
- **`input_schema` is the JSON Schema, verbatim.** yog neither validates nor
  rewrites it: it is the host's statement to a model, and any narrowing here
  would be yog inventing a contract it does not own.
- **`subject_cwd` is the one optional fourth fact** (bl-77be, PROTOCOL 2):
  `true` states that the advertising box consents to run this tool at a
  working directory the invocation names — §5.4's worktree lane routes on it.
  Absent reads false, rides only when true, and a mistyped value refuses at
  the read. It is advertised rather than kept local because it is the fact the
  SERVER routes on; it stays checkable because the box that stated it is the
  box that enforces it (thrall refuses a carried cwd against an unconsenting
  entry, in band, naming the key).

Nothing else. There is no version, no enable flag and no per-workspace list —
each would be a fact yog stores and cannot check.

**It names no client, and that is the gesture.** The identity a set lands under
is the **intake's** — the connection's certificate common name, read exactly
where §4's scoping reads it. A `client` field on the wire would let any
connection overwrite any other's set, which is the authorization the certificate
has already decided. An intake carrying no client identity — the `gestures/`
deposit inbox and `yog gesture` (both `local`, §4.1; the window carries a leaf
of its own since bl-ae05 and is not among them) — **refuses in
band**, with a sentence: a caller who typed this at a terminal made a category
error worth naming, not an authentication failure worth hiding. The threading is
the act-side twin of `ConsumerCtx::answer_as`: one `caller` on the dispatch
`Deps`, carrying who is asking and who else is connected.

**An advertisement into NO workspace is refused, naming the registration**
*(bl-6b14)*. A set reaches the workspaces its client is registered in, so a
client registered in none presents it to nobody — and that was answered `ok`,
with the set stored, no line on stderr, no row on the trail and no row in any
roster (a roster is per workspace, and this client is in none). The documented
way to provision a second machine produced exactly that state: `yog wire-certs
WIRE_LEAF=<name>` issues a leaf and registers nothing, so the foot dialled,
handshaked, advertised, parked on its mailbox read and served nobody — silently,
at both ends, with its only stated remedy a CA rotation.

It **refuses** rather than warning, because a foot's only reader is a program
and a program acts on an `ok`; and it refuses **before the store**, so nothing
is written for nobody to read. The remedy is one act and it is named in the
sentence: write that common name's registration on the box that holds the CA
(§8.4's note — the `enroll` act that used to adopt such a leaf is retired),
then reconnect — a set is presented once per connection, which is this
section's own traffic ruling. The mint's own success text now says the same
thing from the other end: a leaf it issues is registered nowhere.

**One identity has one reader, and an advertisement is what takes the queue**
(bl-1462, twin of thrall bl-2d78; the rule below is bl-96e0's). The store is
keyed on the identity and was last-writer-wins, so any connection bearing the
certificate could present the empty array and be answered `ok`; from then on
every invoke for that client was refused server-side for a tool that plainly
existed, while the host sat there healthy and holding a full set. The host
cannot notice on its own — the set is presented when a channel is taken up and
after each hand-off, and re-presenting before every read would double the
traffic to say a thing that had not changed. What that reasoning assumes is
that nothing else writes the set, and nothing in the protocol made it true.

bl-1462 answered with two refusals, and **the second of them was wrong in the
case that matters most**. It refused an advertisement that would change the set
while that client held a parked read, on the reading that a parked read is a
machine serving right now. It is not: `Mailbox::take` sleeps between looks for
the whole thirty-second hold and nothing in that loop learns its peer's socket
closed, so a process a supervisor has just killed is still "serving" for the
rest of its hold. A foot restarted after its tool document was edited was
therefore refused its advertisement — which a foot reads as final, so the
process exited, was restarted, and was refused again — and a foot restarted
with nothing changed was let through and then refused its own first read by
its own corpse. Both waited out a claim nobody was behind.

**The rule** (operator, 2026-11-18: *a restart is an activation, and it should
be able to tell the server it is ready to go*). It needs no version, no
generation and no receipt, because the gesture already exists — a process
presents its set when it takes a channel up, and never while its own read is
parked:

- **An accepted `advertise` ends whatever `invocations` read its certificate
  holds.** The set comes into force, the reader slot is free before the
  advertisement is answered, and the read that caller makes next is the
  reader. A restart is serving again in the time it takes to dial twice,
  whether or not its set changed. An advertisement that is *refused* — invalid,
  registered nowhere, unwritable — ends nothing.
- **The read that was ended is answered, never dropped**: the ordinary
  `invocations` reply with no rows and one more key,

  ```json
  {"ok": true, "kind": "invocations", "rows": [], "superseded": true}
  ```

  within one look of the mailbox (an eighth of a second). When the process
  behind it is dead the answer goes nowhere, which is the restart. When it is
  **alive** — a second process bearing the same certificate — it has just been
  told that a newer activation took its queue, which is the thing bl-1462 was
  for: the worry was never that a machine might lose its queue, it was that
  *neither end would learn it*. A foot that reads the key stops that channel,
  naming why, and does not dial again: its own next advertisement would end
  the read that replaced it, and two processes taking a queue from each other
  in turn is the pathology with a longer period.

  `superseded` rides only when true and is **edition 29** (§3.2): an optional
  key on a reply already answered, so no bump. A reader that ignores it reads
  what was true before the key existed — a hold that ended with no work — and
  asks again, where it meets the refusal below.
- **A bare `invocations` never takes the queue.** A second read under a
  certificate whose read is parked is refused in band, naming the client, as it
  always was: a read states nothing about who is entitled to the queue, and a
  process that is entitled says so by advertising first. A **pushing** read
  (§5.8) does state it — `holding` is a host saying what it holds — so it
  takes the slot exactly as an advertisement does, and the read it replaced
  is answered `superseded`. The claim is RAII
  inside the mailbox and is *one read's*, told from its successor's by a token
  — so a superseded read is handed nothing more, and on its way out it does not
  release the slot the new reader holds.

  **The claim's life is still the hold and not the connection's** (bl-0a74).
  `Mailbox::take` drops it on the way out, *before* the caller writes the
  answer, so a peer that vanished without a FIN frees the slot within one
  hold's width for a client that only reads. No foot is such a client — every
  one advertises on taking a channel up — so against a server of edition 29 or
  later a foot does not meet this refusal from its own predecessor at all;
  against an older one it does, and waits it out as before (§5.3).

**Work the ended read's process held is the lease's, unchanged** (§5.3, §5.6,
§5.7). The new activation's first read is the acknowledgement any read is: a
hand-off nobody answered goes out again under the id it was first handed, up
to the bound; a run that had begun to post is answered in doubt and handed to
nobody. Supersession adds no case — a superseded activation is a foot that
stopped, and that already had an answer.

**Not built: the server noticing a parked serial read's peer has gone.** (A
pushing read's heartbeat is a write, so the server does learn — when a write
fails, which for a peer gone without a reset is the kernel's retransmission
bound, §5.8.2; the host's reconnect takes the slot over before that matters.) It
would free a dead reader's slot without anyone advertising, and nothing now
waits on that. The answer path holds no socket — a read is answered from a
`Peer` and a request — so the probe is a seam through the listener, the intake
and the dispatch; and a clean TLS close leaves an alert ahead of the FIN, which
a peek cannot tell from a request. What it would still buy is one hand-off of a
lease not spent on a dead read, and §5.6's bound already prices that.

**And a third durable fact: when this client last spoke** *(bl-d542, PROTOCOL
14)*. §5's two facts could not tell a ghost from a sleeping machine: `present`
reads `false` for a client that spoke ten seconds ago and for one that has never
once connected, and on a CLI seat it reads `false` for everything, because every
verb opens and closes its own connection. So on a workspace driven from a
terminal the roster was a list of names — and the operator's `rm` (§4.1) was
unusable, because no row said which was safe to delete.

`clients/<client>/seen` holds unix seconds, written at the wire intake once per
request, and `reply/clients` rows carry an optional **`last_seen`** — absent for
a client that has never dialled, which is the reading that matters. It sits on
the durable side of §5's own rate-of-change line: a connection is not a blip,
and the question ("is that machine real") is asked about a client that is not
connected now. It is best-effort by construction — a stamp that cannot be
written costs the roster a column and never refuses the gesture it was riding.

**The receipt says whether the server WROTE** (`{"kind": "advertised", "ok":
true, "wrote": true|false}` — bl-66d4, PROTOCOL 8). The answer used to be the
same `ok` whether the document changed or was found identical and compared, so
a box re-presenting an unchanged set and a box restoring a set another
connection had blanked read alike, and the second event — two processes
claiming one machine's name — reached no log on either side.

It is **false on the ordinary re-presentation**: every reconnect makes one, and
so does every §5.3 hand-off, since the foot re-asserts at the end of each
(thrall bl-2d78). A box that presents once per channel sees `true` on its first
presentation and never again. **A `true` on any later re-assertion is the
machine learning it was disarmed while it was absent**, and the sentence it
prints is the whole remedy — the window is the one the rule above cannot
reach, because a serial foot executing a tool holds no parked read (§5.8), so an
advertisement made in that window ends nothing and tells nobody.

It is not an echo and §8.1's test still holds: the stored set after the write
*is* the set the gesture carried, so answering the set would be one fact said
twice. `wrote` is a fact about the **document**, and it is the one fact in this
exchange the advertising box cannot compute for itself. **Required rather than
optional-absent-reads-false**, because absent would read as *"nothing was
restored"* — the reassuring answer — on exactly the build too old to tell; a
field that exists to make one event audible must not be silently false. The
server already computed it (`registry::tools::store` answers "did it write" and
the dispatch discarded it), so what landed is one field on one reply and no new
verb.

An answer on the wire rather than a trail note because both parties can act on
what they are told and only one of them reads a trail — and one reader at a
time because §5.3's redelivery predicate reads "the client asked for work
again" as "it did not finish what it holds", which is exact only while one
connection at a time may ask.

**A name collision inside one client's set declines loudly**, naming the token;
a collision *across* clients is legal and ordinary — two laptops both offering
`Bash` — and disambiguating them belongs to the act that loads one.

**The document.** One file per client, in that client's own directory:

```text
<yog-state-root>/clients/<client>/tools.json   the advertised set, one JSON array
```

One document per **client**, not one per registration: a tool set is a fact
about a machine, and §2's registration listing already says which workspaces see
it, so writing the array under every registration would be one fact stored N
times. Its element spelling **is** the wire's — one encoder, spent by the codec
and the file alike, because a stored set and a presented one spelled twice drift
within a week. The server writes it only when it differs from what is stored, so
a re-presentation on every reconnect touches no mtime. An unreadable or
undecodable document reads as the empty set, which is also what a client that
has never advertised reads as — no reader carries two cases.

**Presence lives in RAM and has no leave verb.** The listener takes a
connection-scoped guard the first time a connection names its client and drops
it when that connection ends, however it ends; the map is a **refcount** per
identity, because one client may hold two seats and the second closing must not
unsay the first. The `Mutex` sits in `src/state.rs` (the crate's lock
chokepoint) and the operations beside it in `registry::presence`.

**A connection that says nothing for two minutes has ended** (bl-1421). That
bound is protocol-visible and every client must know it: the server sets a
read timeout on each accepted socket, and a read that expires ends the serve
loop exactly as an EOF does — the presence guard drops and the thread returns.
It exists because "however it ends" was not true of the case it was written
for: a peer that vanishes **without a FIN or an RST** — a sleeping laptop, a
changed network, the relay switch §1 calls canonical — leaves the socket
ESTABLISHED with no kernel timer against it, so the read blocks forever, the
roster answers `present` for a box that is gone, and a box that flaps
accumulates one leaked thread per flap.

It is **a bound on the transport, not on the wait**, and thrall's channel
states the same two minutes from the other end for the same reason: the
server's longest legitimate quiet is a follow-class hold — thirty seconds
(above, and §5.5) — and then an answer, so a client parked for hours is a
sequence of answered reads and never one read held for hours. No client idles
past it: a foot re-asks the moment it is answered, a seat dials per gesture
(§10), and a third client that held a connection open and silent for longer
would find it closed under it, which is why the number is stated here rather
than left to the implementation. **A pushing read (§5.8) is the one read held
for hours**, and it keeps the same bound from the server's side: while it is
open the server is writing, not reading, and it writes a heartbeat frame every
thirty seconds, so a host times the connection by the frames it receives.

**A timeout is "the connection is gone", never a retry.** It fires mid-record
as readily as between records and rustls has no clean resume from a half-read
frame, so there is one arm and it is the EOF arm. The client's remedy is the
ordinary one — dial again. It is not a sweep over
presence, which has no timestamp and would become stored state that can
disagree with the map.

**The roster is the read.** `Query::Clients {workspace}` →
`Reply::Clients([{client, present, tools}])` joins the three at the moment it is
asked — the §4.1 registration listing, the presence map, each client's stored
set — so nothing is cached and a flap needs no invalidation. It is scoped like
every other read: an unregistered workspace earns the resolver's own
`unknown workspace "x"`. The window paints those same rows from the same
function (`registry::roster`), memoized per derivation with the live set in the
key. The §5 **client-management tool** the model reads is a separate surface and
is not this — it is §5.2, and it is built on this read.

### 5.2 The tool, the load, and the client's own config (bl-c907)

**`clients` is granted, not injected beside the grant** (bl-52b7, round-1
triage ruling 3: *a grant is a grant*). litany's grant gate permits a name that
is in the role's `providers.yaml` `tools:` grant **or** injected by the host —
so a host that declares unconditionally is a host that grants unconditionally,
and every role's grant was silently widened by whatever any registered machine
advertised. Measured, and it is the worst case rather than a corner: a
**compactor**, whose grant is empty in litany's own template and whose
deletion-only confinement its `docs/PRINCIPLES.md` states as a guarantee, was
correctly refused `bash` by that gate, then called `clients {"op":"load"}` and
made thirty arbitrary shell calls on a registered machine inside the server's
own git worktrees. The empty grant bought nothing.

So yog's injection now declares **nothing at all** — `clients` and the loaded
set alike — unless the calling agent's role is granted `clients`. The loaded
set rides the same answer because loading is the act `clients` exists to
perform: a role that may not load may not keep what a load left behind. The two
facts it reads have one home each and yog stores neither: the **role** is
litany's dispatch commit subject (its ARCH §2.5), and the **grant** is
`roles.<role>.tools` in the `providers.yaml` of the config that governs the
agent, read through §9.4's own block grammar. Every unreadable fact answers
*granted nothing*.

**The operator consequence, stated because it is not automatic.** litany's
shipped template grants the worker the whole tool pool and the pool does not
contain `clients` — it is yog's tool, not litany's. A conversation that should
drive its machines through the roster therefore needs one line of its
workspace's `providers.yaml`: `tools: [… , clients]`, written through the §9.4
picker or the §9.3 raw editor. Nothing yog does re-adds it, deliberately: a
fixed point that put `clients` back at every start would be the unconditional
injection again, wearing a config file. The **worktree lane** (§5.4) is
unaffected — it routes a name the role was *already* granted, which is the
distinction the whole ruling turns on.

**One tool, named `clients`, four ops.** Its subject is the roster, which is
why it is one tool rather than one per op — and why loaded remote tools still
surface as individually named definitions of their own. litany's
`docs/DESIGN_MCP_BRIDGE.md` §6 ruling binds a host too: a generic
`call {client, tool, arguments}` would collapse the role grant, the grant gate,
the tool control and every future policy into one bit.

**The same question was re-put by bl-71d0 as a *wrapper meta-tool* — one
declared tool carrying an untyped payload — and refused again, with two reasons
of its own.** It loses **emission-time validation**: the provider validates the
wrapper's schema, and the wrapper's schema says nothing about the tool actually
being called, so a malformed call becomes a runtime refusal on a far machine
instead of a model correcting itself before it emits. And it forces the
**adjudication chokepoint to unwrap a payload** before it can see what is being
asked — judging a string it must first parse, rather than a call. Its one
virtue is discovery without a server-side change, and that is exactly what
`load` already delivers on a surface the model reads and the chokepoint can
see. §5's host-qualified naming is the alternative, and it costs no new verb.

The declared schema:

```json
{"name": "clients",
 "input_schema": {
   "type": "object",
   "properties": {
     "op": {"type": "string", "enum": ["list", "get", "load", "unload"]},
     "client": {"type": "string"},
     "tools": {"type": "array", "items": {"type": "string"}}},
   "required": ["op"]}}
```

- **`list`** — every client registered in this workspace, which hold a live
  connection *right now*, and how much each advertises.
- **`get {client}`** — one client's detail: its presence, each advertised tool
  with its description, and the name that tool would become callable under.
- **`load {client, tools}`** — those definitions become callable from the next
  step on.
- **`unload {client, tools?}`** — they stop being declared at the next paid
  cache miss (see *"A subtraction lands at the next paid miss"* below; it was
  *the next assembly* until litany 0.0.12). `tools` is optional and absent
  means *that client's whole loaded
  set*, which is the ordinary case: an agent that has finished with a machine
  has finished with all of it, and making it spell out what it loaded turns
  done-here into a recall exercise. An empty array is not that spelling — it is
  still an act with no effect and still declines, because a model that meant
  *all of them* must be told rather than answered with a no-op it will read as
  success.

Every answer opens with the instant it was observed at, because presence is true
only then and a line that did not say when it was read would be a claim about
now. Every refusal is in band and non-zero: an unknown op, an identity this
workspace has not registered (**absent**, §4 — the same sentence a name nobody
seated earns), a tool the client does not advertise, a server that did not
answer. Nothing here ever mutates the prefix.

**A load resolves whole or not at all, and so does an unload.** Every named
tool must be advertised right now; one miss refuses the whole act, because a
partial load leaves the model believing it holds a tool it does not. The mirror
is the reason for the second: every named tool must be one the document
actually holds, and one miss refuses the whole act, because a partial unload
leaves the model believing it dropped a tool it still declares. The belief
desyncs in one direction or the other and neither is acceptable.

**The two acts resolve against different authorities, which is the whole
asymmetry between them.** A load's authority is the roster, so it needs the
server and carries the observation's date. An unload's is the durable document
on the box the driver runs on, so it asks no server and deposits nothing — a
finished host can be dropped while the server, or the machine, is down. That is
the same reason this section already gives for declaring: *"declaring touches
nothing but disk, so a slow or absent server can never change the prefix"*.

**The client is half of every name.** An unload names a client and, optionally,
tools *that client* contributed; two machines both advertising `Bash` are two
loaded tools, and dropping by bare tool name would silently change which
machine a name reaches. A client this conversation has loaded nothing from
refuses rather than answering an empty success — the wholesale form's version
of the same rule, and the only way a model learns its recollection was wrong.

**The presented name is `<client>_<tool>`, always.** §5.1 leaves the
cross-client collision — two laptops both advertising `Bash` — to the act that
loads one. Prefixing *conditionally* would make a tool's own name depend on what
some other machine advertises, so a name the model already learned could change
under it; one rule and no case. A composed name a provider's tool block would
refuse declines at the load, naming it.

**That unconditional prefix IS §5's host-qualification** (bl-71d0), and reading
it as a collision fix undersells it: the name is the locality, so there is no
tool a model can call without having said which machine answers, and no case
where two hosts' schemas have to be reconciled under one name. The underscore
is the joiner because it survives the providers' tool-name grammars —
`loaded::callable` refuses a composed name that would not (alphanumerics, `_`
and `-`, at most 64 characters; checked at the load act, not at the call, so a
model never learns a name a provider will refuse) — and the punctuation is the
only part of this that is negotiable.

**The loaded set is durable, and its document is**

```text
<yog-state-root>/loaded/<workspace>/<agent>.json
```

Durable because a driver is not: each step is a fresh process, so a set held in
RAM would be unloaded by the next hop and "callable from that turn on" would be
false. It sits under yog's own state root rather than in the workspace, which is
the conversation's git repository.

**The definition is frozen at the load act**, name, description and schema
together, and re-read from that document at every assembly — never from the
client's live `tools.json`. That is §5's own rule (bl-bc7c) rather than a
shortcut: a prefix that changed when a client reconnected would put a
connectivity-rate fact inside the model's cached context, which is the defect §5
was amended to remove. The staleness freezing admits is corrected where §5
already corrects it — *"a client refuses a tool it no longer carries"*, in band,
at the call.

**Subtraction is an explicit act, and there is no inheritance** (bl-3455).
`unload` removes entries from the same document. It is still true that nothing
but an explicit act
of the agent's own ever changes the tool surface — `unload` is a second such
act, not an exception to the rule. The set belongs to the agent that loaded it;
a fresh conversation, and a freshly dispatched subagent, starts clean and loads
what it needs through the `clients` tool every agent always has.

**Emptying the set is not a special case.** The last unload leaves an empty
array, and a document that is absent, unreadable or empty already reads as the
same nothing every agent reads before its first load — so no reader carries a
second case, and a load after an unload is an ordinary load.

**A subtraction lands at the next paid miss, not at the next assembly**
(litany 0.0.12, upstream bl-b902's ARCH §5.5; yog bl-9ced). This paragraph used
to say the opposite, and the opposite is what it cost: an unload is a *prefix*
edit, provider caching reads a request in cache order — tools, system, messages
— and every byte ahead of the transcript tail that moves re-bills everything
behind it. So dropping a tool the agent had finished with re-billed the whole
transcript at the step it landed, which is a bill nobody chose to pay for a
subtraction the model loses nothing by not hearing about yet. The server now
holds it: the request keeps sending the tools array the previous step sent,
byte for byte, until the model, the system slot or the first wire message moves
for some other reason — a config edit, a retarget, a compaction landing — and
then the current composition goes out whole with every pending subtraction
riding it. **An addition is never held**, so `load`'s *"callable from the next
step on"* above is unchanged and exact.

**Three things this does not change, and they are the ones a reader will
doubt.** The `clients` op still lands its edit on the document immediately, so
the durable set and the answer the model reads are both current at once. A call
into an unloaded name is still refused in band exactly as before, so the held
declaration is never a tool the model can actually reach. And nothing about
this is yog's to schedule: the queue's home is the previous step's own
`request.json`, litany reads it back at the next step, and yog holds no boundary
flag, no list of boundary kinds and no second tree path — which is why the
amendment here is one of *wording* and no code moved.

**bl-b6f9 is where the general form still lives.** That ball is *"context
maintenance is queued against the inevitable cache miss"* — a maintenance act
merging into the operating branch at a moment the miss is already inevitable —
and the tools array is the one prefix slot upstream has now done. The rest of
that ball (a mid-run `load_skill` still inserts into the body and re-bills from
its position; a config edit that moves the soul, the model or the descriptor cut
is a paid miss by ruling) is untouched.

**Why this is here and not in the model's own hands.** The operator's standing
principle is that context management happens in yog: what an agent declares is
a property of the conversation the server holds, so the act that changes it is
a tool this side offers rather than a discipline a model is asked to keep.

**The loaded set is declared for the driven agent, per assembly** (bl-fd24;
litany bl-ddaa). litany's seam asks `tools()` *for* an agent — the same
`workspace`/`agent` discriminants every routed call carries — so the injection
reads that agent's loaded document whatever verb fired the driver. Before the
amendment the binding read the pair off its own argv, `prompt` (which mints
its agent) answered none, and a conversation's first driver declared only the
`clients` tool for its whole drive: it could load — the load answered
"callable from the next step on" — and could never call, because the grant
gate enumerates exactly what `tools()` declared. The control that proved it:
the same conversation's identical load worked first try when a deposit resumed
it under a verb that named the agent.

**Where the injection runs, and what it may touch.** It is installed by the
`yog litany` arm (DESIGN §16.7 W11) at `Fx::tool_injection`, which puts it
inside the **driver** — a child process, not the server. Two consequences, both
load-bearing. Declaring touches nothing but disk, so a slow or absent server can
never change the prefix. Answering a `clients` op needs presence, which is
server RAM by ruling, so it asks through the door §3 already reserves for the
world's own residents: `Query::Clients` deposited into the `gestures/` inbox and
its reply read back with the one reply codec. **No verb and no transport were
added** — the roster read is the one bl-4e08 landed. The child folds the same
state root the server writes, because the world hands `XDG_STATE_HOME` down to
every process it spawns (DESIGN §16.2). Every wait carries a bound and ends
early on litany's stop flag, which is the router obligation litany states and
cannot enforce.

**The tool host's own config, and why the advertisement is derived from it.**
The far end of the wire holds one operator-authored document, out-of-world
because it describes *that machine* — `<yog-data-root>/tools.json`, the sibling
of `wire/` and of the world subtree, for the same reason the key material is
(§8): a reseed must not take an operator's file with it.

```json
[{"name": "Bash",
  "description": "run a command in a shell",
  "input_schema": {"type": "object",
                   "properties": {"command": {"type": "string"}},
                   "required": ["command"]},
  "command": ["/usr/local/libexec/yog-tools/bash-tool"],
  "cwd": "/srv/work"}]
```

The first three keys — and an optional `"subject_cwd": true` (bl-77be) —
**are** §5.1's advertised element, verbatim; `command` and
the optional `cwd` are the local half. `subject_cwd` is the worktree lane's
per-tool consent (§5.4): this box will execute that entry at the working
directory an invocation carries, overriding the entry's own `cwd`. It is the
operator's statement about the machine, in the machine's own file, and
deleting the key deletes the capability — the severability the whole document
exists for. The client presents the advertisement by
reading this file and dropping the local half — one document, two readings — so
what a host offers and what it can actually run cannot drift, which is the whole
of why the config is not a second list beside the advertisement.

`command` is an **argv, spawned directly**. There is no shell and no
interpolation of the invocation's input into it: a shell would make the declared
schema advisory and turn an operator's config into a command-injection surface
for anything the model can type. The invocation reaches the command exactly as
litany's own tool contract already delivers one (its ARCH §3.3): the
`tool_use.input` JSON on stdin, bytes on stdout, the exit code the verdict. So a
tool host's executable is the same kind of program a local pool tool is, and the
capture that comes back is the same three facts.

JSON rather than TOML for one reason: `input_schema` is JSON Schema carried
verbatim (§5.1), and any other syntax would make the operator transcribe it.

### 5.3 The routing leg and the client-side executor, as landed (bl-024b)

**Four boundary verbs, and the wire gained none of them** (§3). Two are the
tool host's — `invocations`, the follow-class read that waits for this
machine's next work, and `complete`, the act that answers one — and two are the
asking side's: `invoke`, which queues a call for the machine that advertised
the tool, and `capture`, which polls for what came back. Since bl-77be an
`invoke` — and the `invocations` row the far machine is handed — may carry one
optional field, `cwd`: the subject's location (§5's worktree lane), set only
by the lane and honoured only under §5.2's `subject_cwd` consent. That field
and §5.1's consent flag are the two shape moves PROTOCOL 2 versions; the
corpus ledger is what forced the bump. All four are ordinary
gestures in all three serializations, typable at any seat, and the compile
gates (`codec`, `line::spell`, the dispatch and answer matches) are what
enforced it.

**The identity is the intake's at three of the four**, exactly as the
advertisement's is (§5.1): a connection drains its own queue, answers its own
invocations, and collects its own captures. A `client` field on the read would
let one connection take another's work. An intake carrying no client identity —
the `gestures/` deposit inbox and `yog gesture` (§4.1; the window is a
certificate-bearing client since bl-ae05) — **refuses in band**
on the two that are a tool host's, with a sentence. `invoke` is the exception
and names its client, because there the identity is the **addressee** rather
than the author. *(Since bl-e0c9 a connection's `invoke` reaches only a machine
it shares a registered workspace with — §5.7,* The `bz` arm, as landed*.)*

**A handle that is not yours is absent, not forbidden** (§4). A completion
quoting an invocation addressed to another machine, and a poll on a handle this
caller never posted, both earn the sentence a handle nobody minted earns. A
refusal that confirmed existence would be the disclosure §4 excludes.

**One reply for one subject.** `invoke`, `complete` and `capture` all answer
`Reply::Routed { invocation, partial?, capture? }` — the slot **as it stands
after the call**, which is the `Marks` discipline (a receipt is a re-read, never
an echo). `capture` is absent rather than empty while the far machine still runs
it, so a reader never has to tell "not finished" from "finished saying nothing";
`partial` (§5.7, bl-d414) is absent until a machine has posted for the slot.

**What that read cannot say is "never", and PRESENCE IS NOT THE FACT THAT
WOULD SAY IT** *(bl-6023)*. A drive killed a foot mid-invocation, polled
`capture` for two minutes and got the same `ok:true` with no capture at one
second and at two, on an invocation whose answer was never coming — and filed
that the read should consult presence, which the server does derive and which
did clear on its own. **It must not.** Presence is connection-scoped and *"a
host dials per ask and drops the connection the instant the answer is read"*
(the lease paragraph below): a foot that is *running the tool right now* holds
no connection and is therefore not present, which is why
[`invoke`](`src/boundary/routing.rs`) deliberately does not test presence
either. A capture read that said *"the client is not connected"* would say it
of every healthy in-flight call, which is worse than saying nothing — it is
the same non-answer wearing an alarm.

**The facts that would answer it are the slot's own, and they are two.** How
long the slot has stood, and whether the invocation is **leased** — handed to a
host and not yet re-queued — or sitting on the queue with nobody having asked
for work since. Those separate *"nobody has picked this up in N seconds"* from
*"a host took it N seconds ago and has not come back"*, which is the operator's
actual question, and the mailbox holds both already. They are **fields gained
on a shape in use** — which, when this was written, meant a `PROTOCOL` bump
and a four-repository act (§3). *(Corrected by bl-0369: since bl-e598 a gained
field is an edition and bumps nothing (§3.2), so that reason expired. §5.7
designs the lease half — `partial`'s presence on `reply/routed`, landed by
bl-d414 at edition 28 — and the slot's age is still unsaid.)*

Until then the standing answer is the one the routing module already states:
**the patience belongs to the caller**, who is the only party that knows how
long its tool is worth waiting for, and a slot older than an hour is swept.

**The mailbox is RAM, beside the presence refcount, and swept.** An invocation
in flight is a fact about *this process for the seconds a tool takes*, not a
fact about the world, so it is not a file (`src/registry/mailbox/slots.rs`, the
fourth lock carve-out). A slot lives from the post until the capture is read,
and a post older than an hour is swept — a driver that died mid-invocation
costs one entry rather than a leak.

**Hand-off is not delivery, so an unanswered invocation is redelivered**
(bl-e658, twin of thrall bl-9261). The read parks for the mailbox's whole hold
and a thread asleep in that loop has not learned that its peer's socket is
gone, so marking a slot spent where it is handed to the answering code loses
every invocation posted into a dead parked read — silently, and for the hour
until the sweep, because *absent* is documented above as *still running*. The
mark is therefore a **lease**, and the thing that ends it is the client's own
next follow-class read: every slot that client was handed and this server has
no capture for goes back on the queue at the moment it asks for work again.
*(A pushing host's read says which slots it still holds, and only the others
go back — §5.8; what follows is the serial read's.)* The connection cannot be the lease's scope — a host dials per ask and drops the
connection the instant the answer is read, so a lease released on connection
end would re-queue an invocation at the moment it was correctly delivered.

**Which makes the leg at-least-once, and the invocation id is the idempotency
key.** The trade is deliberate and it is not symmetric: what the latch bought
was silence — an invocation nobody ran and nobody was told about — and what the
lease costs is a second run in the one case where a host executed something and
its `complete` never landed. A redelivery carries the **id it was first handed
under**, so a far end that must not run a thing twice has a stable name to
dedupe on and needs no field of its own to get it. Nothing on the wire moved:
`invocation` is the id the follow-class read has always carried.
**Since bl-2bd5 the lease is bounded and the swallowed capture is not
re-run**: three hand-offs, then the server answers the slot in doubt as a
capture of its own, and a foot posts the capture it still holds ahead of its
next read rather than letting the lease re-run the tool (§5.6).

**One reader per client identity is what makes the predicate exact.** "The
client asked for work again" only means "it did not finish what it holds" while
one connection at a time may ask. Two parked readers under one identity is two
processes claiming one machine's name, and §5.1 never allows it: a second read
is refused in band (bl-1462), and an advertisement ends the first before a
second can begin (bl-96e0). That is this predicate's precondition, not a
decoration on it.

**A capture is text, and the transcode happens once.** A capture ends as a
model's tool result and a model's message is text, so the *executor* transcodes
its child's bytes at the one place bytes stop being bytes, and nothing
downstream carries an encoding case. A tool whose output is not UTF-8 loses
exactly the bytes no string can name, which is the trade every other §11 file
read already makes.

**The executor is the thrall (§5.4), and it is not in this crate.** It reads the
§5.2 config, advertises the projection of it, and then loops: `invocations` →
run → `complete`. It runs **serially** — one invocation at a time, which is what
makes a busy host hold no read. **No read is not no machine** (bl-3b4b): the
server tells a working machine from a sleeping one by the job it handed it,
and §5.7's listings and named reads keep a busy machine in sight. **Against a
server of edition 32 or later a host pushes instead** (§5.8): one read held
open, every invocation started as it arrives, none waiting on another. *This paragraph named `yog tool-host`, a client mode
beside `yog seat`, until the severance (bl-7942) took every client out of yog:
the crate now holds a listener and no dialler at all, and the sentence stood
long enough to send a reader after `src/wire/host/` that had not existed for
days.*

***The no-reconnect ruling is reversed at the channel and kept at the process***
*(bl-0a74).* It read: *"it **does not reconnect** — a channel that fails is an
exit naming the failure, because restart policy belongs to the supervision the
operator's machine already has, and inventing one here would be yog deciding how
a box it does not administer runs a program."* The premise is sound and the
conclusion does not follow, because **supervision restarts a process and the
roaming case does not kill one**. §1's canonical box sleeps, changes networks
and crosses a relay switch: TCP drops, the channel's thread ends with its
sentence, and the foot process stays healthy — serving its other servers, if it
has any. A supervisor sees an exit code that never comes. From that moment the
server believes this box is gone (presence is connection RAM, correctly) and the
box believes it is serving, and nothing on either side says otherwise until
somebody restarts a process that never failed.

So a foot **redials its own channels**, with a backoff that settles rather than
spins — a box in airplane mode must reach a slow cadence, not burn a core — and
still **exits when it cannot be a foot at all**, which is the part supervision
was always the right owner of. It is not a session resume and there is nothing
to resume: presence re-forms as it does for any fresh connection, the
advertisement rides the connection already, registration is durable server-side,
and an invocation in flight when the wire died is the mailbox's lease (above),
not the redial's. **A redial is also a coarser instance of the §5.1
re-assertion** — it presents the set again on the new connection — which is why
the two are one subject and not two.

**A redial takes its own queue back, because it advertises first** (§5.1,
bl-96e0). A read parked when its connection died does not leave until this
server tries to answer it, and until edition 29 a redial inside that window met
the one-reader refusal naming this very client and had to wait a hold's width
for a predecessor that was already gone. The redial's advertisement now ends
that read, so the read that follows is granted at once.

**Against a server older than that, the refusal is still its own predecessor,
and still retryable.** The claim's life is the mailbox's hold and not the
connection's — `Mailbox::take` releases it on the way out, before its answer is
written — so the stale predecessor is gone within one hold's width (thirty
seconds) whether or not the socket has been noticed. A redial loop that treated
that sentence as final would turn the first blip into the permanent stop this
reversal exists to end. What a foot must treat as final is the other answer:
`superseded`, which no predecessor can send.

**A tool runs under two deadlines, and they measure different things.** The
host's own bound terminates the child (SIGTERM then SIGKILL, the cascade the
crate already owns) and answers the shell's `timeout` verdict with a sentence;
the driver's longer patience stands behind it for the case where the whole host
process went away — and only for that case (§3.3, bl-d9ad): while the machine
spoke within thirty seconds the patience is not spent, so a call queued behind
another job, or a tool a streaming foot is still running, is waited for.
Neither is a knob: a server that has not answered is down,
and a tool that has not answered is working. *(§5.7 designs the successor for
a foot that streams: the host's fixed bound gives way to the asker's own
listening, and a refused post is what terminates the child.)*

### 5.4 The thrall, and the local execution corpus (bl-1dd3)

**A thrall is §5.3's executor, severed into a separately installed component**
(§12) and carrying a foot-grade leaf (§4.2). Its entire wire surface is the
three gestures a foot may send: advertise once, wait on `invocations`, post
each capture with `complete` — in one post today, and in N ≥ 1 under §5.7,
which is also where a model call becomes one of the invocations it serves. **The transport is unchanged in every
particular** — it dials per ask and holds a connection only while it is
*waiting*, so a busy thrall holds no read (§5's presence amendment; §5.7 is
how the server still knows it is there) — *the serial transport; against a
server of edition 32 a thrall holds one pushing read open throughout (§5.8)*
— and **nothing
in the path is the server speaking first** (§3's routing ruling). Founding the
repo is bl-1dd3's other half and lands there; this section is what it
implements against. **It has shipped, and it is the only executor** — the
interim reading, *"until it ships `yog tool-host` is the same executor reached
by a verb"*, expired with the severance (bl-7942, §5.3).

**The thrall owns the local execution corpus, and yog owns none of it.** This
is the bl-37fd ruling's sharpest consequence and it inverts what the tree does
today:

- **Workspace substrate access is a thrall tool.** Balls operations, repo
  tools, the shell of a checkout — anything that reads or writes a working
  tree — reaches an agent as a tool the thrall on that box advertises, and
  never as an integration inside the server.
- **yog exposes server acts only** — agent lifecycle: start a conversation,
  deposit, interrupt, stop, compact, fork. Those are acts on the *world*, which
  is the thing yog holds. Everything that happens on a *machine* is a thrall's.
  **This is the destination, not a description of the tree**: today's boundary
  carries the balls family, the config writes, the files and git reads and the
  rest, because today one process is server, seat and foot at once. Each moves
  under §12's migration order, and the sentence above is what each move is
  measured against — nothing NEW goes into the server that a thrall could
  advertise.
- **A thrall beside the server is the normal install, not a special case.** The
  single-box operator runs both and registers the local one, and that registration
  is an explicit act (§12's "ship inert"). There is no in-process shortcut for
  the co-located case and no unix socket beside the wire: one transport, one
  code path, no place for a bug to hide (§12's "front door only"). The
  co-located thrall pays a loopback handshake per invocation, which is
  microseconds and buys the property that the local case and the remote case
  are the same case.

**The compactor's procedure pair is a server act, and yog answers it**
(bl-dfce, operator ruling 2026-08-29). litany injects tool definitions from two
sources, not one: the host's injection (§5.2) and the calling role's own
**procedure**, which today is exactly `write_summary` / `mark_for_deletion`.
Since the seam inverted (§5's pipeline ruling) the server's router is total, so
that pair arrives at yog's router like every other name and yog has to say
where it belongs. **It belongs here, and the subject-locality invariant decides
it on its own**: *"a tool executes where its subject lives"* — `write_summary`
writes the conversation's own summary onto the compactor branch and
`mark_for_deletion` nominates that same conversation's files, so the pair's
subject is the conversation, the conversation lives on the server, and no
machine and no thrall is involved. §12's *front door only* is not narrowed by
this; it governs execution **on a machine**, which this is not. Shipping the
pair to a thrall would send a box that does not hold the world a request about
it — the adjacent move §5 already forbids for the world fold. The principle the
ruling states, and which this is the first instance of: **context management
happens in yog.**

**Performed at litany's own front door, never reimplemented.** litany
defines what the pair *does* — the summary numbering, the refusal to nominate
the dispatch entry, the staged removal — and yog restates none of it. The
router re-enters `<driver_target> tool <name>`, the third hop litany's own
resolution addressed before the inversion, with the caller identity on the
child's environment and the `tool_use` input on its stdin; the child is yog
under the `litany` namespace, standing in the same world. One definition of the
acts and it is upstream's. **The name set is closed and enumerated in exactly
one place in code** (`src/tool_host/server_act.rs`): two rows, because the
procedure is the only second source of injected definitions litany has. A third
would arrive there as a row, never as a prefix test or a name shape.

**The tool control still sees the pair, and no carve-out was needed.** litany
adjudicates in the tool window, *before* the executor is entered, for every
name — injected ones included. So `yog tool-control` judges these two exactly
as it judges every other invocation, and yog's router, which lives inside
execution, could not exempt them if it wanted to. Nothing about the chokepoint
moves.

**A name nobody offers is now a refusal yog renders.** With the router total
there is nothing to hand an unowned name back to, so the injection answers it
itself: non-zero, the reason on stderr, indistinguishable from the "no such
tool" an absent binary produced behind the front door. That is §12's ship-inert
posture reaching its natural edge — a server with zero registered thralls refuses
every ordinary call in band **and still compacts**, because compaction was
never a machine's work. Since bl-5710 it also still **reads and writes its own
worktrees**: the three names litany implements take the lane's last rung
below rather than a refusal.

**The conversation-subject worker grants are server acts too** (bl-77be,
which widened bl-dfce's set from two to six). litany's shipped worker
grant carries eight names, and under the total router seven refused —
subagents, inter-agent messaging, the skills corpus and every act on the
conversation's own worktree all dead in band. The remedy is not one mechanism
but the subject-locality audit, name by name:

- **`dispatch`** mints and launches a child conversation — branch, goal
  deposit, driver launch, all on the workspace the server holds. Server act.
- **`message`** deposits into another conversation's inbox. Server act.
- **`load_skill`** copies a server-disk skill (`<data-root>/skills/<name>`)
  into the agent's server-disk worktree. Server act.
- **`cd`** writes the agent's working-directory mark, a ref on the workspace,
  and validates the path against the filesystem that holds the worktree.
  Server act — and its validation being server-side is consistent with the
  lane below, whose consenting box holds that same filesystem.
- **`bash`, `read_file`, `apply_patch`** are execution and filesystem acts at
  the conversation's working directory: they take the worktree lane below,
  reaching a consenting machine where the operator registered one and
  litany's own front door where none consents (the lane's last rung, bl-5710).
  Never a server act, because a server act never consults the roster.
- **`multi_tool`** never reached the router at all — litany's own step
  loop fanned it out, and each inner name was judged on its own subject.
  **The name retired upstream at litany 0.0.8** (litany bl-99bb): a program
  composing the agent's own tools is what the envelope was for, so the built-in
  and its fan-out are gone and the tool window answers no name itself. The row
  is kept as an obituary because a transcript that already names it still
  assembles.

**Two more rows at litany 0.0.8** (bl-fe43, bl-81cc), each admitted by the same
audit and neither a machine's:

- **`python`** runs a program the model authored — and the program composes the
  agent's own tools. The built-in generates a `litany_tools` module with one
  stub per tool the injection declares, each stub a `<driver_target> invoke` of
  litany's own front door, and it lands every inner call's record under the
  agent's in-flight `steps/<agent-id>/<NNN>/tools/<tool-id>-<k>/` (litany
  `docs/DESIGN_CODE_EXECUTION.md` §2.8). The step record is the server's and so
  is the door the stubs re-enter, so the act is the server's. Server act.
- **`search_history`** runs a fixed-string pickaxe over the workspace's
  `agents/*` refs — every agent's transcript, not just the caller's (litany
  `docs/DESIGN_CONTEXT_ECONOMY.md` §4). A foot holds no repository at all, so a
  routed one would search nothing and answer *nothing found*: the worst answer
  a search can give, because it is indistinguishable from a true miss. Server
  act.

**One more at litany 0.0.11** (bl-ebef), admitted by the same audit:

- **`remember`** appends one durable fact to `facts.md` in a config commit on
  `proposal/<agent-id>` — a BRANCH of the workspace repository, staged for the
  operator's `litany proposal … --accept` (litany
  `docs/DESIGN_LEARNING_LOOP.md` §3). It writes no file in the working tree at
  all, and a foot holds no repository, so a routed one would have nothing to
  commit onto. It is also the door that makes litany's new lineage refusal
  survivable: `litany config` and `litany proposal --accept` now refuse under
  `LITANY_TOOL_ID` (upstream bl-d273), and a refusal with no door leaves an
  agent asked to remember something with no answer at all. Server act.

**One more at litany 0.0.12** (bl-9ced), admitted by the same audit:

- **`read_tool_output`** pages the cut middle of one of *this agent's own*
  captures back out of `steps/<agent-id>/<NNN>/tools/<tool-id>/output.json` —
  the diagnostic record litany lands beside the step, on the server's disk,
  under a domain bound that is one string equality against the caller's own
  `LITANY_CONV_BRANCH` (litany `docs/DESIGN_CONTEXT_ECONOMY.md` §7). Its
  subject is the agent's record and never a working tree, and a foot that holds
  no `steps/` tree could only answer *no such address* — `search_history`'s
  worst answer again. It is also the recovery the §3.3 bounded projection's own
  cut marker names, so a routed one would make the marker point at a door the
  model cannot open. Server act — and, for the same reason, an intrinsic
  `Read` row in the capability control (DESIGN §8.6): without one it would fall
  to the routed lane and be held Opaque on every call, demanding an operator
  answer for the one way out of a cut the harness imposed.

The server-act name set stays closed and enumerated in exactly one place
(`src/tool_host/server_act.rs`), now ten rows, and the mechanism is bl-dfce's
unchanged: re-entry at litany's own front door with the caller identity on
the child's environment — and, since the seam hands it over (litany bl-ddaa),
at the caller's **resolved working directory**, which is the server's own
contract for in-process built-ins (a relative `cd` resolves against where the
agent stands). An eleventh row is a deliberate act with this audit's question
asked again.

**Every spawn the router makes carries the invocation's own id** (bl-fe43;
litany's §3.3 stdio contract as amended by litany bl-e8d7). `LITANY_TOOL_ID` is
the `tool_use.id` the server records the call under, and it rides the child's
environment beside `LITANY_CONV_REPO`/`LITANY_CONV_BRANCH`, so the id the child
reads and the record directory on disk cannot disagree. A routing host is
handed that id on the invocation and owes it on any spawn it makes, exactly as
it already owes the cwd. `python` is the act that cannot work without it: the
built-in names its own record directory from that variable. **The routed leg
owes nothing here** — the spawn a machine makes is the foot's own, and the id
addresses a directory on the server's disk that no foot holds.

**And the re-exec target answers `invoke`.** A stub's `subprocess.run` reaches
the world's `litany` shim, which is a re-exec of yog under the `litany`
namespace; the arm is litany's thin binding and builds one `Fx` for every verb,
so the injection this router lives behind is installed for `invoke` exactly as
for `advance` and `tool` — a program's inner invocation is adjudicated by the
same router as any other invocation, with no verb table of yog's own to fall
out of step (`tests/litany_invoke.rs` drives the real shim both ways).

**The worktree lane** (bl-77be). A granted, unqualified name that is neither
the `clients` tool, a server act, nor a loaded host-qualified instance is a
**workspace-subject attempt**: its subject is the conversation's working tree,
the worktree lives on the server's box, so the subject already chose the
executing box — which is why a bare name is not a call with an implicit
location, and why §5's locality-rides-in-the-name rule for *loaded* instances
is not contradicted. The router resolves it against the workspace roster: the
ONE registered client that both advertises the name and consents to
workspace-cwd execution (`subject_cwd`, §5.1/§5.2) executes it, and the
invocation carries the conversation's resolved working directory — the
mark-or-worktree resolution the server already performs, crossing the seam as
`RoutedCall::cwd` (litany bl-ddaa). Zero consenting advertisers is an in-band
refusal naming **the one way out that is one** — the operator marks an entry
`subject_cwd` on the box that holds this server's worktrees — and saying
outright that loading a host-bound instance is *not* that (bl-68e1, below).
More than one is a config ambiguity,
refused naming every claimant: one adjudication decision must stand for
exactly one execution on one machine (§5, no broadcast). The consenting box is
normally the co-located thrall — the normal install above — because it
actually holds the worktrees; a box that consents without holding them earns
honest in-band failures from its own end (thrall refuses a directory it does
not hold, naming it). Front-door-only is untouched: a routed call is the same
adjudicate → mailbox → execute → capture pipeline every call takes, and the
server executes nothing in its own process. **Zero consenting advertisers is
no longer the end of the lane** — see the last rung below (bl-5710) — but for
every name litany does not implement it is still the refusal, unchanged.

**A foreign name in the grant now needs the operator's `rules:` row**
(bl-d281, DESIGN §8.6). The lane's first rung is reached by a *granted* name,
and the names it was built for are the shipped ones — `bash`, `read_file`,
`apply_patch` on the box that holds the worktree. A name outside the server's
pool is a different act: yog's birth fold prunes the worker grant to what this
install can call, because a grant is durable and a pin is not and a retired
built-in left in one is misclassified on every call. The keep for a foreign name is a
`capability.yaml` `rules:` row naming its class — which such a grant needed
anyway, since without one the §8.6 control classifies it `opaque`, with no
stated reach. So
the configuration the lane wants is unchanged in substance and now stated in
two files instead of one, and a stale grant no longer looks like a deliberate
one.

One shape this deliberately is not. **Not a narrowed grant**: cutting the
shipped grant back to an envelope would stop the decoys and give nothing back —
the capabilities the grant names are real and the audit above houses each. (The
envelope that spelling named, `multi_tool`, has since retired upstream, so the
alternative no longer even exists to take.)

**The lane's last rung: the server performs its own built-ins** (bl-5710,
operator ruling 2026-08-31: *ship some basic tools — a default install must be
able to write a file*). bl-77be closed with a second rejection beside the one
above — *not server-side execution*, on the argument that answering `bash` at
litany's front door would be the server executing machine work in its own
process. **That rejection is reversed here**, and what it cost is the reason:
the shipped worker grant offers `bash`, `read_file` and `apply_patch` to every
model, a bare server is the default install, and with no foot registered every
one of those calls refused. A conversation on such an install opened with
`apply_patch`, spent a step per refusal, and ended having written nothing —
five refused calls and seven round trips, measured. A server that cannot act
on its own worktrees is not inert; it is dead, and ship-inert was never meant
to reach that far.

So the lane is a **ladder**, and its rungs are ordered by how explicit the
operator's intent is:

1. **Exactly one consenting machine** — a registration plus a `subject_cwd`
   key, both operator acts. It wins, unchanged: bl-77be's landing stands, and
   an operator who wants the work on a particular box still gets it there.
2. **More than one** — the config ambiguity above, refused naming every
   claimant. An ambiguity the operator authored is a defect to tell them
   about, never a reason to quietly execute somewhere third.
3. **No consenting machine, and litany implements the name** — performed
   at litany's own front door, `<driver_target> tool <name>`, the
   compactor pair's mechanism unchanged: the caller identity on the child's
   environment, the `tool_use` input on its stdin, and the conversation's
   resolved working directory as the child's cwd.
4. **Anything else** — the refusals above. A pool name an operator granted
   has no litany implementation behind it, so it keeps the sentence that
   names the registration.

**A refusal names ways out, and a way out that lands the work somewhere else
is not one** (bl-68e1). Rung 4's two sentences used to offer the loaded lane
*first*, as the remedy the model could take unaided — *"use the clients tool
to see this workspace's machines and load what one advertises"*, *"load it
with the clients tool to run it in that machine's own directory"*. That offer
is wrong on the lane's own premise: a workspace-subject name's subject is the
conversation's working tree, so the subject already chose the box, and running
the same argv on a different one is not the act the model was refused. It is
worse than wrong in practice, because **a loaded invocation carries no
directory at all** — §5's locality-rides-in-the-name definition — so the far
foot runs it in whatever directory its own process inherited. That is exactly
the directory thrall's DESIGN §3.4 refuses to resolve a relative `cwd`
against: *"a place nobody wrote down, which changes when the unit file does,
and which nothing in the running system reports"* — the refused case reached
through a different door.

A drive took the offer, and nothing at the boundary could tell. Every write,
every test run and every `ls` the model made to check itself happened in the
foot's inherited directory, so the check could not fail; the conversation
reported success with output quoted, and the bound directory was empty.
`/files` and `/work-diff` read the conversation's own tree, so a run that
built in the right place and one that built in the foot's scratch answer
alike. **So the refusal names only the operator's config edit** — the one act
that puts the work where its subject is — and names the load as what it is
not, in one clause carrying where a loaded instance would run and that nothing
this conversation can read would show what it wrote there
(`src/tool_host/subject/refusal.rs`, `NOT_A_REMEDY`, the one home of that
sentence). The lane still *has* a loaded rung and the `clients` tool still
loads; what ended is a refusal recommending it for a subject it cannot serve.

**What that rung does not concede.** §12's front-door invariant says the
server executes nothing **in its own process**, and it still does not: the act
crosses litany's own front door as a child process, which is the same door
the compactor pair takes and the same one litany's own resolution addressed
before the seam inverted. yog restates none of what the three names *do* —
`litany tool <name>` is the one definition, upstream's. And subject locality
is not bent either: the conversation's working tree lives on the server's box,
so the server's box is the box subject locality already named. A co-located
thrall is the *explicit* way to reach that box and still wins; the front door
is the default, because a default install has no foot.

**The rung's set is closed, and since bl-e654 it is *derived* in exactly one
place in code rather than listed** (`src/tool_host/subject.rs`, `performs`):
`litany::cmd::BUILTIN_TOOLS` — litany's own constant, exported since litany
0.0.5, upstream bl-4cbb — **minus** `server_act::NAMES`. The two admitting facts
are unchanged and are now *stated by the partition itself*: a row's subject is
the conversation's working tree (it is not a server act), and litany
already ships an implementation of it (it is a builtin). What the partition
leaves today is `apply_patch`, `bash` and `read_file` — three rows — and those
literals live in the test that audits the partition, not in yog's prose or its
source. yog restates no name it does not own, so an upstream builtin added or
renamed moves the rung by moving litany's constant, and reddens that one
test rather than silently disagreeing with a stale copy. A fourth row is still a
deliberate act with both questions asked again, upstream, and never a prefix test
or a name shape.

**Local config gates what a thrall enables**, and it is §5.2's document
unchanged: `<yog-data-root>/tools.json` on the thrall's own box, operator
authored, with the advertisement derived from it by dropping the local half. A
tool absent from that file does not exist as far as the wire is concerned —
which is the severability the whole arrangement rests on: what a box will run
is decided on that box, by the person who administers it, in a file, and
removing a capability is deleting a config entry rather than editing anything.

**Server-side adjudication is unchanged and still fails closed.** The
invocation crosses `yog tool-control` exactly as it does today, before it
reaches a mailbox. Foot grade narrows what a thrall may *say*; it widens
nothing about what it may be *asked*, and the two questions do not meet.

**The containment honesty carries over verbatim** (§5): *"execution happens on
a machine the adjudicator cannot inspect. Adjudication judges the invocation
exactly as today; any containment beyond that is whatever the client enforces
locally, and the design must not claim otherwise."* Severing the executor into
its own installable does not change this by one word — if anything it makes the
sentence more literal, since the box now runs a different program, by a
different name, that the server never shipped.

**MCP enters only as a thrall-local bridge, and it is ruled** (bl-df52; the
design is thrall's DESIGN §6, thrall bl-3b03). A thrall is an MCP *client* on
its own box: it speaks the protocol to a server it spawns there and advertises
that server's tools up the wire as ordinary §5.1 elements — a pinned tool is a
line in the foot's tool document whose `command` is the thrall binary in its
bridge verb, so the document gains no key and this section's advertisement
gains no field. **yog never learns MCP** — not a verb, not a schema field, not
a transport — because a protocol in the server is a second vocabulary on a
surface §3 keeps down to one, and the bridge belongs where the servers are:
the box that holds the database, the credential and the runtime. The
litany-side placement litany's bridge document framed — a `litany-tool-mcp`
binary in the external-tool slot — has no executor in this suite: the router
above is total and the lane's rung 4 refuses a pool name with no server
implementation behind it, so a bridge there would be a binary nothing forks.

Three consequences reach this document, and none of them moves the wire:

- **Adjudication reads the invocation, and a pinned tool's is unreadable until
  the operator says otherwise.** The call arrives at `yog tool-control` as
  `<client>_<tool>` with an input shaped by the server's schema — no `command`
  field — so bl-72bd's routed lane classifies it **opaque**, which the shipped
  table passes (bl-42c7; it held until the hold was removed, and there is no
  per-call answer any more). What states the tool's reach is a `rules:` row in
  the workspace's `capability.yaml`
  keyed on the host-qualified name (bl-b65d), the operator's own statement of
  what that tool on that box reaches — the class a raised floor or a `table:`
  row then judges. Only the operator can say it, which is why the row is
  deleted where policy is. It is
  host-qualified because the same server on two boxes is two trust decisions,
  which is what locality-rides-in-the-name already says. A shell-shaped MCP
  tool — one whose input carries `command` — is classified by its line like
  every other shell.
- **The foot never advertises a class.** MCP servers annotate their tools
  (`readOnlyHint`, `destructiveHint`, `openWorldHint`); thrall's pin verb
  prints them for the operator writing that row and puts none of them on the
  wire, by §5.1's own rule — a fact yog stores and cannot check is not a
  field.
- **Credentials stay on the box.** A server's token is in the server's own
  argv or the wrapper the operator wrote there, in the local half of the
  document, which never crosses (§5.2). A foot is per box and per registration,
  so a credential's reach is the foot's; a workspace that must not share one
  is served by its own foot.

**And the web tool is the first pinned server** (litany bl-4409, closed
superseded). A fetch is a machine's act and the server executes none (this
section's first ruling), so it is neither a server act nor a thrall feature:
it is the reference `mcp-server-fetch` pinned into the foot's example document
(thrall bl-b6ab), which needs no credential — the acceptance story litany's
§7 Slack swap never ran for want of one. `bash` reaching the web is already
visible to the control (`curl` and `wget` classify open-world in the shipped
ruleset); what the pinned tool adds is a name in the roster and a row in the
policy.

### 5.5 The follow lane's frame is an append (bl-3655)

**A `Query::Follow` frame carries what landed since that read's previous frame,
not the whole answer.** This is the ruling a seat implements against, and it is
one rule with no flag and no case:

> Absorb every frame of a read, in order, onto an empty fold. What you hold
> after the last frame you have received is what you paint.

Three consequences fall out of it and none needs a field:

- **A read starts holding nothing**, and the server's reader is minted per held
  connection and opens the response file at byte zero — so the **first** frame
  of any read is the whole tail so far. A seat that dropped a connection
  mid-answer re-asks and is whole on its first frame, with nothing to
  reconcile. That is the property the old whole-text frame existed for, and it
  is kept.
- **The one-shot answer is unchanged.** An intake that cannot hold a connection
  (§3: the streaming form is not a second form) is answered `Reply::Follow` with
  the accumulated tail — which is a stream of one frame absorbed onto nothing,
  i.e. exactly the rule above. Two reads by the same seat are two reads: the
  second starts holding nothing, so it replaces rather than appending.
- **The fold is the crate's own and the seat may copy it.** `Stream::absorb`
  accumulates text in stream order and lets the newer delta kind win, and its
  contract is `fold(a).absorb(fold(b)) == fold(a ++ b)` on any line boundary.
  The server gathers its frames with that same operation, so a server frame and
  a seat's accumulation agree by contract rather than by coincidence.

**The wire spelling did not move, and that is the hazard worth stating.** The
frame body is still `{"delta": "text"|"thinking", "text": "…", "thinking": "…"}`
— `delta` names the kind of the last content event, as it always did, and the
two text fields are now the *appended* part rather than the accumulated one.
The corpus ledger records field paths and types, so it cannot see a change of
meaning under an unchanged signature: nothing forced a version bump and none was
taken. PROTOCOL 2 is unreleased, so the move is free; a seat consuming this lane
(the mobile seat's protocol-2 follow-up) must consume this section with it.

**Why the trade flipped.** The whole-text frame was idempotent per frame and
order-independent, which is a real property and was the right first answer on
loopback. Its cost is **quadratic in the answer's length**: one measured reply
was 32 frames, 416 bytes of answer, 8,310 bytes on the wire — 20x, and that is
the *floor*, measured on two sentences. The same frame density over an
eight-hundred-word answer is half a megabyte for five kilobytes of text. This
lane exists for a phone on a mobile link watching a long answer write itself,
and §6 already says a client holds "key material and RAM" — RAM is precisely
what makes the accumulation cheap to keep locally, and a seat is already holding
the accumulated text in order to paint it.

**Frame count is not addressed and is deliberately left alone.** Coalescing —
a minimum interval or a minimum new-byte count — was the cheaper half-fix
before the frame carried an append; with the append it buys only per-frame
envelope overhead, which is linear rather than quadratic and is the tick's
question (§7.2's write cadence), not the frame's. Adding a second mechanism to
save bytes the first one already stopped multiplying is mechanism for its own
sake.

**The frame carries the tool window beside the prose (bl-5305, PROTOCOL 15).**
A `Query::Follow` frame body gained `tools`, a list of window transitions
appended by the same rule the fold obeys — concatenate the lists of a read's
frames in order, and a one-shot answer is that concatenation taken in one look.
Two entries per call come off disk and both are transitions, because litany
lands `input.json` immediately before it dispatches a call and `output.json`
when the capture returns (litany ARCH §3.3), so the pair of file existences *is*
the window opening and closing:

    {"tool_use": "toolu_01", "tool": "box2_Bash",
     "input": "{\"command\":\"hostname && uptime\"}"}
    {"tool_use": "toolu_01", "exit_code": 0}

**There is no third transition** (bl-42c7, major 20). From `PROTOCOL` 17 an
entry could carry `held` — the capability control's reason for parking a call
before the executor was entered — and the lane stayed open across a park. The
control parks nothing now (DESIGN §8.6), so the key is **removed at major 20**:
no entry carries it, the codec does not read it, and a conversation is live or
at rest exactly as its lease says. §3.2 carries the migration note.

- **`exit_code`'s presence is the status**, not a second field: absent is a call
  in flight, present is one whose capture landed. There is no arm for "complete,
  status unknown" and therefore no way for two readings to disagree.
- **The closing entry restates nothing.** A follower holds the opening entry the
  name and input rode on, keyed by the same `tool_use`; a second copy of one
  fact is exactly what this lane's byte budget was cut for.
- **The machine a routed call ran on is already in `tool`.** §5.1 presents a
  loaded remote tool as `<client>_<tool>`, always and never only when ambiguous,
  so the recorded name says where the call went. The server does not split that
  composition back apart and does not join the registry instead — the registry
  answers *where it would route now*, which is a different question from where
  it ran.
- **`tools` is required, empty included.** Absent would make "this build has no
  tool window" and "nothing ran since the last frame" one shape, which is
  `reply/advertised`'s `wrote` argument at PROTOCOL 8 said again.
- **`input` is bounded and rendered on one line**, through the same elision the
  §4.2 trail's argv summary takes: a tool input is arbitrary JSON and a whole
  file body is an ordinary write argument, while this lane exists to be read
  *while* it streams. The cut keeps both ends — the head says which command, the
  tail says which invocation of it.

**The capability answer is retired** (bl-42c7, edition 33). `request/answer`
and `reply/answered` — the operator's verdict on a parked call, with the
`scope` it stood over (bl-94a5) — are gone with the hold they answered. A seat
that still sends the op hears the in-band refusal any unknown op earns
(§3.2's retirement rule).

**The lane's subject moved with it: a follow read follows a STEP, not a model
call.** The server keyed the read on the open `response.json`, which is one
call, so the stream terminated the instant a call settled into its `tool_use`
blocks — before the first command was dispatched, leaving the lane dead for
exactly the minutes the window exists to carry. It is now keyed on the step
directory, and two liveness readings tell the halves apart:

- **a driver holding the lease** (yog DESIGN §3.5's `Live | InFlight`) is what
  makes a step worth following at all, and it is what the tool window is
  answered under;
- **a model call actually streaming** (`InFlight`) is the narrower fact, and
  only it opens the prose half. Between the calls of one step the response file
  is settled and `Query::Transcript` already carries it, so opening it would
  paint the answer twice.

Nothing else about the lane's ending moved: the step advancing, or the tree
going away, is still this stream ending — the seat swaps to the committed entry
and re-asks — and the one-shot answer answers both halves on the same two
readings, so a seat that can hold a connection and one that cannot describe one
moment the same way.

Why it is on this lane at all: for a conversation editing its own worktree the
omission was defensible, because the work is on disk and a diff is a read away.
For one administering a MACHINE it is the wrong omission — the box is precisely
the thing an operator cannot inspect afterwards, and the tool call is the only
record that it was touched. `Query::Transcript` recorded every capture in full
the whole time; it was the live view that dropped them, and the live view is the
one an operator has open when a command they did not expect is about to run on
their server.

### 5.6 Completion is not delivery — the lease is bounded, the exhausted one is answered in doubt, and a swallowed capture is re-posted (bl-2bd5)

**The lesson, and the one lane that lacked it.** Distinguish *completion* (the
tool ran) from *delivery* (its capture reached the asker), and where the two
can come apart be honest that the leg is at-least-once: deliver an unsent
answer without re-running the work, bound the retries, and say so when the
bound is spent. Two of this document's three lanes already had it. A seat's
answer is a **read** of a durable transcript, re-asked freely and whole on its
first frame (§3, §5.5) — there is no send to lose, so delivery of a *result* is
at-least-once by construction and nothing here amends it. The gesture inbox
answers a dead claimant's gesture **in doubt** and never re-runs it (yog DESIGN
§8.5, bl-d1f1). The routed tool lane had the lease (§5.3) and nothing else:
an invocation nobody answered was handed out again on every redial until the
hour sweep, a capture the wire swallowed on its way back was dropped by the
only party holding it, and neither the model nor the operator was told either
had happened. This section is the tool lane catching up, in three rulings, and
the fact each ruling rests on has exactly one home.

**Ruling 1 — the fact "this box ran it" lives in the foot's own in-flight
channel state, for as long as that process lives, and nowhere else.** thrall
holds no world (its DESIGN §2), and bl-9261 refused an id ledger for reasons
that still hold: a remembered set of ids is memory across the gap the redial
refuses, and *suppressing* a redelivered run without answering it would leave
the server holding a slot with no capture — the silence that ball was about,
reintroduced from the client side. What that refusal did **not** reach is the
capture the foot is already holding on its stack at the moment a `complete`
fails on the wire. Today `run::hold` drops it and lets the lease re-run the
tool; the honest move is to **post it first on the next dial**, before that
channel's first follow-class read — because the read is what releases the lease
(§5.3), so a capture posted ahead of it lands on a slot the server still holds
with no capture, and the driver collects a result the box computed once.
*(A pushing host needs no such order: an id stays in its `holding` until its
final post is answered, so the read never releases it — §5.8.)*
That is the lesson's *"an unsent answer is delivered without re-running"*,
and it is not the ledger: no id set, no dedupe, nothing that outlives the
process, **one** capture per channel, held for an interval with a name — until
the next channel's first act is answered, landed or refused. bl-9261's second
reason said the interval had no name; posting rather than waiting gives it
one, and that is the whole of what is reversed. A refusal of the re-post is
dropped, never `Over`: the server that refuses it has swept the slot, restarted,
or already handed the driver an answer, and a foot that ended its channel over
a capture nobody was waiting for would be turning the ordinary case into the
terminal one. Idempotence is **not** declared per tool and the absence is
deliberate: a declaration would be a second fact about a tool, authored on the
box and read on the server, that could only ever be trusted as far as the
operator's own containment claim (thrall DESIGN §3.5) — and a `read_file`
declared idempotent is still a tool whose second run costs a second read of a
world that may have moved. The one property this design needs from a tool is
none; what it needs from the *path* is that a run whose capture the foot still
holds is never run again, and that is Ruling 1.

**Ruling 2 — three hand-offs, then the server answers the slot in doubt**
*(narrowed by §5.7 for a foot that streams: a slot that has received a post is
answered in doubt at once rather than handed out again; the three hand-offs
stand for a slot nobody acknowledged)*. A
slot counts how many follow-class reads it has been handed to. The second
hand-off is the redelivery bl-e658 bought — the at-least-once leg, kept. The
third separates a blip from a poison invocation: a box that dropped twice
running one tool, with its own redial series in between, is a box that tool is
killing, and a fourth hand-off would be a loop the hour sweep ends rather than
a retry. So at the read that would hand it a fourth time the server instead
**writes the slot's capture itself**: non-zero exit, empty stdout, and one
sentence on stderr naming the client, the count, and the instruction the
gesture lane already gives — *handed to this box three times and never
answered; each hand-off may have run it; read the world before acting again*.
It is then a capture like any other: not offered again, collected by the
driver's ordinary poll, passed through to the model as the failed tool result
it is, so the model sees the attempt count in the one place it sees anything.
No wire shape moves and `PROTOCOL` stands: the capture is the one spelling
(§5.3), and an exhausted lease is a transport failure of exactly the class
§5.3 already lets be *"a sentence of yog's own"*. This is the gesture lane's
answer under the gesture lane's contract — the server fills the reply slot in
doubt, and the recovery is a read, never a re-send — so the two lanes now
state one contract from two ends, differing only in *when* the server can
know: there, at boot from a lock the kernel dropped; here, at the count.
A `complete` that lands late on an in-doubt slot the driver has not yet
collected **overwrites it**, because a real capture is better than a doubt
*(this slot is one nothing was ever posted for; §5.7's streamed run, ended in
doubt after text arrived, takes no more posts)*;
one that lands after the collect is refused as any spent handle is, which is
the behaviour a swept slot has always had.

**The expiry is already two numbers, and no third is added.** What the model
waits is the driver's patience — `tool_host/remote::patience`, two minutes —
which ends with a sentence of its own naming the client and that it *"may be
offline or asleep"* — and which, since bl-d9ad, does not run while that
machine spoke within thirty seconds (§3.3). What the map holds is the hour
sweep, which bounds the server's RAM and not the attempt: by the time it runs
no driver is polling, and a capture landing on a slot nobody will collect is
freed by the sweep exactly as before. The lesson's day-long window is a
messaging platform's number; here the asker's own bound is the honest one, and
a bound the asker has already walked away from is a leak, not a contract.

**Below the cap the redelivered run IS marked, and the exit this paragraph
named was taken at a lower price than it quoted (bl-0655).** It used to read
that a redelivered run is not marked, and that the carrier for *"this is
attempt two"* would be a field on `Reply::Routed` — three decoders and a
`PROTOCOL` bump — bought only if a driven run ever showed a model misreading a
redelivered capture. A driven run showed exactly that: a foot killed and
restarted mid-flight ran `echo RUN >> …; sleep 40; wc -l < …` twice on the box,
and what the model was handed was `Exit code: 0` and the number `2` — a capture
indistinguishable from one clean run, whose only evidence of the double was the
answer itself, which the model then reported as fact. On a real box that is a
double `apt install`, a double log rotation or a double migration reading as a
single one.

**The mark is a sentence on the capture's stderr, so no wire shape moves and
`PROTOCOL` stands.** The field was the wrong carrier and the bump was not the
reason: litany renders a tool result from exactly three facts — exit code,
stdout, stderr (its ARCH §3.3) — so a fourth would be a fact only a decoder
could read, on the lane whose reader is a language model. The server writes it
where the model is already looking, in front of the capture rather than behind
it, because the bounded projection cuts what a long capture ends with. It is
the same sentence Ruling 2 writes, said earlier and without giving up: the
client, the count, *each hand-off may have run it*, and *read the world before
acting again* — one clause, one home
(`src/registry/mailbox/doubt.rs`), three endings.

**It is written where the count and the capture meet, which is `complete`.**
Not at the collect, so the mark is stored rather than added by a reader and the
receipt, the transcript and the driver's result carry one text; and not at the
hand-off, because a box being told it is attempt two is a fact it can do
nothing with. Two silences fall out of the count rather than out of a case:
`handed == 1` is the ordinary run and says nothing, and **Ruling 1's re-post is
not a redelivery** — the foot posts its held capture before that channel's
first follow-class read, so the slot is still at one when it lands, and the
path that exists to keep a box from running something twice is exactly the path
that stays quiet.

**Ruling 3 — the mailbox stays RAM across a server restart, and the durable
home of a tool result is the step record.** A capture the foot posted and no
driver has collected when the server dies is lost, and honestly so: the record
that outlives a process is litany's — the tool's `output.json` under the
step directory, and the tool-result entry the step commit seals into the
conversation (yog DESIGN §5.1 #28a, #29) — and it is reached **only** through
the driver's collect. Persisting the slot would put a captured result in two
places for the seconds between the foot's post and the driver's poll, and
make a crashed driver's abandoned answer durable, which is the reason §5.3
gave for RAM in the first place. What changes is the sentence: a driver that
outlives the server polls a handle the new server never minted, through the
inbox that did survive, and is refused in band — today *"answered already or
expired"*, which names two causes and omits the true third. It gains *this
server restarted since it was posted* and the in-doubt instruction, so the
refusal is the same sentence the gesture sweep writes, and the driver that
died with the server is the orphaned-tail state the transcript already shows
(yog DESIGN §3.5's liveness beside `steps_view/orphan`).

**Refused: a per-client acknowledgement that a seat saw a reply.** The lesson
tracks delivered/failed per platform send because a platform send is the
recipient's only copy. A seat's copy is a re-read, and the only "seen" with a
reader is the seat's own watermark (yog DESIGN §6, `seen[ws][agent]`), which
drives attention and lives where the eyes are. A server-side receipt would
have no consumer: no gesture branches on it, and §14.3 rules that the server
initiates nothing toward a client, so nothing would retry on its absence. A
fact nothing reads is a second representation waiting to drift.

**What proves it.** Server: `src/registry/mailbox/slots/tests/lease.rs` — a
third unanswered hand-off is answered in doubt naming the count, an in-doubt
slot is not offered again, a late completion overwrites an uncollected in-doubt
answer, a capture for a slot handed out twice carries the count while one
delivered once carries nothing, and the restart sentence at both readers. Foot: thrall's
`src/run/tests/redial.rs` — a capture the wire swallowed is posted first on the
next dial and the driver-side slot is never re-run, and a refused re-post is
dropped and the channel reads on. The two suites meet only at the wire's
existing spellings, which is why neither needs the other to run.

### 5.7 A provider call is an invocation (bl-0369)

**The ruling** (operator, 2026-11-17): *the thrall becomes the way brazen is
called. It is the execution channel and therefore the inference channel.* Every
conversation stays in the one server; the model call of a turn may run on any
registered machine, on that machine's own provider configuration and
credentials — a phone sends the message, the server holds the conversation, a
laptop whose sign-in works nowhere else makes the model call, and a third box
runs the tool the model asked for. No third grade, no third role and no second
channel: it is the foot's three gestures (§4.2, §5.4), and the one thing they
lacked was a capture that arrives while it is being produced. **This section
has landed, in three parts and a drive: the server half of the stream**
(bl-d414, edition 28 — *The stream, as landed* below), **the `bz` arm**
(bl-e0c9 — *The `bz` arm, as landed*), **the listings and the sign-in**
(bl-7467 — *The listings and the sign-in, as landed*), **and a turn driven
across two registered machines** (bl-faf3 — *The drive, as observed*, which
also records what the tree was found to disagree with and how each was
settled). The design paragraphs are kept as written; each *as landed* block is
where the code is the authority.

**What is true today, read off the code.** litany makes a model call by
spawning its adapter once per attempt as `<adapter> --json --provider <row>`,
writing one canonical request (the model, the system slot, the whole assembled
context, the tool definitions) to its stdin and reading canonical events, one
JSON object per line, from its stdout; it appends each line to the step's
`response.json` as it arrives, which is the file §5.5's follow lane reads. The
adapter litany is handed is yog's own `bz` arm — brazen linked into the server
and run inside the workspace's directory, so the configuration and the
credentials are the server's, per workspace. `providers`, `catalog`, `models`
and the sign-in (§8.3, §9.27) are that same arm run with a different command
line. So every use the server makes of brazen is one shape: **a command line and
a standard input in; standard output, standard error and an exit code out.**
That is §5.2's tool contract already.

**So `bz` is an advertised tool, and nothing about it is special.** A box that
will serve model calls carries one more entry in its own tool document (§5.2):

```json
{"name": "bz",
 "description": "this box's model access",
 "input_schema": {"type": "object",
                  "properties": {"args": {"type": "array", "items": {"type": "string"}},
                                 "stdin": {"type": "string"}},
                  "required": ["args"]},
 "command": ["bz", "<brazen's envelope flag>"]}
```

The input **is** the command line: `args` is what the server would have typed
after `bz`, `stdin` what it would have piped in. The command is brazen's
envelope mode — it reads that one object from its standard input, **refuses
every flag outside the set a far caller may send**, and otherwise behaves
exactly as `bz <args>` fed `stdin`. The flag's name and the refused set are
brazen's and are not restated here; the reason the set exists is this
section's: an unfiltered command line could name a file to attach, another
configuration, or the flag that prints one, and *nothing credential-shaped
crosses the wire* (§8.3) has to hold against the server too. Deleting the entry
deletes the capability (§5.4's severability). The executing end's environment
is its own (§5): which rows exist and which credentials answer for them is
whatever brazen resolves in the foot's own environment, and a workspace that
must not share a sign-in is served by its own foot — §5.4's sentence about
MCP credentials, unchanged.

Weighed and refused: **one entry per provider row with a fixed command line.**
It needs no brazen change for the model call, whose command line is fixed per
row. But the listings and the sign-in are five more command lines, so a box
would hand-author several entries per row and the server would find each by a
naming convention — a second inventory of what brazen already knows. And
**a wrapper in thrall**, which would put brazen's flag grammar in a second
repository.

**Selection rides in the row's name, and there is no second place to say it.**
A role's `provider` (the workspace's `providers.yaml`, §9.4, §9.14) is either a
bare row — the server's own brazen, exactly as today — or **`<row>@<client>`**:
that row, on that registered machine. It is §5's locality-rides-in-the-name
applied to the one call that had an implicit location. The joiner is `@` rather
than §5.2's underscore because nothing here is bound by a provider's tool-name
grammar, and a row name may itself carry an underscore; it is the qualification,
not the punctuation, that is the rule. The server reads the client off the name
by matching the workspace's own registered clients (§1.5 — a machine registered
elsewhere is absent, and its name is then just a row the server's brazen has
never heard of); where two registered names both fit, the longer wins. No
flag, no verb, no per-workspace "inference host", and litany changes nothing:
it passes the name to the adapter it was handed and records it in the step,
and the server's `bz` arm is where the name is read.

Three things fall out of the name and cost nothing. A role is routed
independently of every other, so a worker can think on the laptop while the
titler stays on the server's cheap row. The model picker needs no new control:
a qualified row is one more row. And **the price table already keys on
`(provider, model)`** (§9.23), so a far machine's row is priced by its own
entry — a subscription row at zero beside the same model metered on the
server — with nothing added to the ledger.

**A bare row is still the server's own brazen, and that is the one path this
does not dissolve.** The seam is single — one runner taking a command line and a
standard input, answering the three streams — and behind it are two executors:
brazen linked into the server for a bare row, the routed leg for a qualified
one. It stays for §5.4's last-rung reason (bl-5710): a default install has no
foot, and a server that cannot answer a message is dead rather than inert.
What removes it is the same thing that would remove that rung — a default
install that founds and registers its own co-located foot — and that is an
operator ruling this section does not take. **A bare row never resolves to "the
one machine that advertises `bz`"**: registering a laptop must not move every
workspace's model calls onto it.

**A credential that lives on a machine is reached through that machine's
foot, and there is no second way** (operator ruling 2026-11-19, bl-0da0). A
bare row answers with what the server's own environment holds, and for a
workspace that is three things: a credential its own sign-in minted into its
wall (§8.3), a key written in the wall's own configuration, or a keyless
endpoint the server can reach. A row whose credential source is a fact about a
box — a file in an operator's home that a sibling tool keeps, borrowed through
an `ambient` block, or a program installed there, run by an `exec` row — is
served by a foot **on that box**, under the qualified name. That holds when
the box is the server's own. A container deployment sees its state mount and
nothing else (README *What mounts where*), so such a row under the bare name
reads `missing`, or names a program the image does not carry, and can never
do otherwise; while the same row on that box's foot answers. **One provider
offered twice — dead under the bare name, live under the qualified one — is
the defect**, and its remedy is subtraction: the workspace's own brazen
configuration does not carry the row, the foot's does, and the role names
`<row>@<client>`. Weighed and refused: **mounting the operator's home, or the
sibling tool's directory, into the container.** It puts an operator's home
inside the server's reach, it borrows a credential the server cannot refresh,
and it is a second road to what the foot already serves. Nothing enforces
this — the server seeds no provider row and judges none (use is attempt) — so
it is a rule about what an operator writes in two files, stated here once.
What it left open — the sign-in for such a row when it has no device endpoint
and nobody sits at the box — is closed by bl-0127: §8.3's pasted-code sign-in
finishes it from any seat.

**The turn, in the order it happens.**

1. A seat deposits a message; the server drives the conversation as it always
   has. litany assembles the request and spawns the adapter with `--json
   --provider <row>@<client>`.
2. The server's `bz` arm reads the qualification and, instead of running
   brazen, posts `invoke` for tool `bz` on that client with `{"args": ["--json",
   "--provider", "<row>"], "stdin": <the request>}` — through the `gestures/`
   inbox, exactly as §5.2's router does, because it too runs inside the driver.
3. The foot, parked on `invocations`, is handed the row, runs its entry, and
   **posts what the child writes while it writes it** (below).
4. The arm polls `capture` and writes each appended piece to its own stdout.
   litany appends it to `response.json` as it does for a local call, so every
   watching seat's `follow` (§5.5) streams with no change at either end, and
   usage, the step record and the transcript are litany's as before.
5. The model's tool call is adjudicated and routed as §5 describes — to the
   same machine, another, or a server act. The inference host and the tool host
   are independent choices.

The model call is **not adjudicated**: `yog tool-control` judges what a model
asks for, and this is the loop's own act. The operator's consent is the row's
name in the role, and the far operator's is the entry in the tool document.

**A capture is N ≥ 1 posts, and the streamed form is not a second form.** This
is §3's framing ruling said of `complete`. Three additions, one edition, **no
`PROTOCOL` bump** (§3.2 — each is a key a reader may ignore):

- **`complete` carries `partial` or `capture`.** `{"op": "complete",
  "invocation": …, "partial": {"stdout": "…", "stderr": "…"}}` appends to the
  slot and says the run is not over; either string may be empty, and a post of
  two empty strings says only *still running*. The post carrying `capture`
  ends the run, and its `stdout`/`stderr` are what was not yet posted. Absorb
  every post in order and the result is the capture — §5.5's rule. A foot that
  posts once, with `capture`, is today's foot unchanged.
- **`capture` takes `since`**, `{"stdout": <bytes held>, "stderr": <bytes
  held>}`: the asker's own count of what it already has. Asked with it, the
  answer carries text from those offsets on — under **`partial`** on
  `reply/routed` while the run is live, under `capture` when it is over.
  Asked without it, the read is exactly what it was: nothing until the end,
  then the whole. An offset is an idempotent ask (§3: asks re-ask freely), and
  it is also the acknowledgement that lets the server drop what was read.
- **`partial`'s presence is the lease fact.** Absent, nobody has posted for
  this slot; present — empty included — a machine is running it. That is the
  half of bl-6023's question (§5.3) a new foot can now answer.

A foot posts when its child has written something or ten seconds have passed,
whichever is first, and holds one connection for the posts of a run (the
listener already serves request after request on a connection). It streams
only to a server whose hello states an edition at or above these stamps
(§3.2's discovery); to an older server it posts once, as now. **Every tool
streams, not only `bz`** — there is no per-entry switch, because a switch would
be a second form. An ordinary tool's asker never sends `since` and reads the
whole at the end, as it does today.

**What the stream changes about the leg, in four rules.**

- **A run lives while its asker listens.** Every `capture` poll stamps the
  slot. A `partial` post for a slot nobody has polled in thirty seconds — or
  any post for one already collected or swept — is refused in band, and **the
  refusal is the stop** *(the post carrying `capture` is exempt from the
  thirty seconds: see* The stream, as landed*)*: the
  foot terminates the child (its own cascade, §5.3) and reads on. No cancel
  verb exists and none is added; §3.1's `stop` kills the driver, the arm dies
  with it, its polls end, and the far model call ends within one silence and
  one post. This is §5.3's *"the patience belongs to the caller"* made
  enforceable, and for a streaming foot it **replaces the box's fixed
  two-minute bound**: a model call outlasts two minutes routinely, and the
  only party that knows how long a call is worth is the one waiting for it.
  The box keeps a bound for the case the asker cannot cover — a server it
  cannot reach for a post ends the child.
- **The first post is the acknowledgement, and an acknowledged run is never
  handed out again** *(this narrows §5.6's ruling 2)*. Redelivery was bought
  for the hand-off nobody received; a slot that holds a post was received. If
  its machine asks for work again without finishing it, or goes thirty seconds
  without a post, the server answers the slot in doubt at once — §5.6's
  sentence, naming how much had arrived — instead of handing it out a second
  time. A reader has already consumed part of the first run, and a second
  spliced behind it is a capture no run produced. An unacknowledged slot keeps
  §5.6's three hand-offs unchanged.
- **The cap is per post, and the slot holds what is unread.** thrall's
  per-stream capture limit was sized to a frame; it now bounds a post. The
  server drops what an asker's `since` has passed and bounds what it holds
  unread at the old figure, saying so on stderr in the old words.
- **Nothing is retried on the wire.** A run that ends in doubt after output
  reached the arm ends the arm's stream without its terminator; litany already
  reads that as a call that died and does not retry it, and the conversation
  rests with the failure where every provider failure lands. A call nobody
  took — the machine asleep or gone for the arm's patience (§5.6's two
  minutes; a machine that is working is waited for, §3.3) — has relayed nothing, so the arm answers it as a canonical `error`
  event naming the client and when it last spoke (§5.1's `last_seen`),
  non-retryable: a retry would queue a second call behind the first.

**The stream, as landed** (bl-d414; `src/registry/mailbox/stream.rs` the
vocabulary, `slots/run.rs` one run's text, `slots/exchange.rs` the post and the
poll). The three paths are stamped **edition 28** in `corpus/shapes.json` and
`PROTOCOL` stands at 19: `request/complete` gained `/partial/{stdout,stderr}`,
`request/capture` gained `/since/{stdout,stderr}` (numbers), and `reply/routed`
gained `/partial/{stdout,stderr}`. A `complete` stating neither `partial` nor
`capture` refuses as it always did; one stating both is read as its `capture`.
On the line they are `/complete <invocation> --partial <json>` and `/capture
<invocation> <stdout bytes> <stderr bytes>`. What the code settled that the
rules above left open, and the one place it corrects them:

- **The receipts.** A `partial` post is answered `reply/routed` with an empty
  `partial` and no `capture` — the lease fact, not an echo of the text. The
  post carrying `capture` is answered the capture as the slot holds it, which
  for a foot that posts once is exactly the old receipt.
- **`partial` is answered only to an asker that sent `since`.** Without it the
  reply carries neither key until the run is over — *the read is exactly what
  it was* is kept to the letter, so the lease fact costs a seat one empty
  `since`.
- **An offset the slot cannot answer from is refused in band**: before what an
  earlier ask acknowledged (that text is dropped), past what has arrived, or
  inside a character. Offsets are bytes of the text as the server holds it,
  the server's own sentences included.
- **Corrected here — the post carrying `capture` is not subject to the thirty
  seconds.** The rule as first written refused *any* post for an unlistened
  slot. But the refusal exists to stop a child, and a `capture` post has none
  left to stop: refusing it would throw away a finished answer, and — for a
  foot that posts once, which never acknowledged the slot — leave the slot to
  be handed out and run again with nobody listening. So it lands as it always
  did and is held for a late asker until the sweep; a real capture is worth
  more than a doubt (§5.6). This is also what keeps today's foot exactly as it
  was.
- **A slot whose `partial` was refused is ended in doubt on the spot**, with
  the sentence below — otherwise a slot nobody had acknowledged would go back
  out at that machine's next read, to be started and stopped twice more.
- **The doubt for a run that had begun to arrive keeps what arrived.** The
  server ends the run with exit code 1, the text already posted left in place
  and one sentence behind it on stderr: §5.6's clause (the client and the
  hand-off count), which of three things happened — the box asked for work
  again without finishing it, it posted nothing for thirty seconds, or it was
  refused a post because nobody was listening — and *after N bytes of stdout
  and M of stderr had arrived*. The silence is judged at the asker's own poll;
  there is no timer.
- **A run that is over takes no more posts** when a machine had posted for it:
  a second `capture` would be absorbed twice, so it is refused as a spent
  handle. §5.6's *a late completion overwrites an uncollected in-doubt answer*
  stands for the slot it was written for — one the server ended with nothing
  ever posted.
- **The redelivery mark (§5.6) goes in front of the first text a run holds**,
  at its first post rather than at the one carrying the capture, because that
  is now where the count and real output first meet.
- **The bound is per stream and the loss is said once.** Each stream holds at
  most the foot's old capture limit unread (a sixteenth of the frame limit);
  text past it is cut on a character boundary and counted, and when the run
  ends stderr gains, outside the bound, *yog: stdout exceeded this server's
  N-byte capture limit; M further bytes were dropped*. Text that arrives after
  a reader has made room is kept, so a cut is a hole in the stream and the
  sentence at the end is what says there was one.
- **The hour sweep measures the last poll**, not the post: a slot somebody is
  still asking about is not an abandoned one, and a model call may outlast the
  hour.

**The `bz` arm, as landed** (bl-e0c9; `src/bz_host.rs` the seam,
`src/bz_host/far.rs` the routed leg). No shape moved, no edition was stamped
and `PROTOCOL` stands at 19: the arm spends bl-d414's three keys and adds none.

- **The seam is `bz_host::run`**, the one function every use of brazen in the
  server already passes — the `yog bz` arm and the in-process runner alike. It
  asks the routed leg whether the command line is its own and otherwise runs
  the linked brazen, whose body is unchanged.
- **What is routed is every command line that names a row** *(widened by
  bl-7467; bl-e0c9 routed the model call alone)*: brazen's data-plane route,
  its model listing and its sign-in, each carrying `--provider <name>` as two
  arguments. Every other word crosses as typed. The provider listing names no
  row and is always the linked brazen's — the server's own reads are what
  append a machine's rows (below).
- **The name is read off disk, with no ask.** The workspace is the arm's own
  wall leaf (DESIGN §16.2) and its clients are the registration files (§4.1),
  so reading a name costs no round trip and cannot fail on a slow server. An
  arm outside any wall routes nothing.
- **The patience is spent only while nobody has taken the call, and it is two
  minutes of the clock** *(corrected by bl-faf3)*. The arm polls every half
  second and gives up once two minutes have passed with no reply carrying a
  `partial`. As first landed it *counted* two hundred and forty polls, and a
  poll is a deposit round trip on top of its tick: driven, a call nobody took
  failed after a little over three minutes under a sentence that said one
  hundred and twenty seconds. Once a machine has posted, the call is worth as
  long as it runs, and a run that stalls is ended by the server's own
  thirty-second rule at the arm's next poll. **A foot that does not stream is therefore held to two minutes for the
  whole call**, which is what its own fixed bound already was.
  **And the two minutes do not run while the machine is working** (§3.3,
  bl-d9ad): a call queued behind another job on a machine that spoke within
  thirty seconds restarts the clock at every poll, so it fails only once
  that machine has been silent for the whole patience. The sentence then says
  *asleep, or gone*, no longer *or busy with another call*.
- **Corrected here — the in-band error covers every failure before a byte was
  relayed**, not only the machine that never took the call. A refused `invoke`
  (the client advertises no `bz`) and a server that did not answer have
  relayed nothing either, and a second failure shape for them would be a
  half stream with nothing in it. The event's `kind` is `far_call` — a tag
  outside brazen's taxonomy, which passes through verbatim and is never
  retryable — and the exit code is the one brazen's table gives an unknown
  kind. For the call nobody took the message names the client, the wait, and
  `last_seen` as a date or *it has never connected*.
- **A run the server ended in doubt is relayed as the capture it is**: the
  text that had arrived is already on stdout, the server's sentence goes to
  stderr, and the exit code is the capture's 1. After a relayed byte nothing
  is ever added to stdout, so litany reads the half stream.
- **A stop is the process dying.** The arm installs no handler; §3.1's stop
  signals the driver's group and the polls end with the process.
- **`invoke` could reach a machine outside the caller's workspaces, and for a
  connection it no longer can.** A call names a machine and no workspace
  (§5.3), so a scoped client could queue work for a box registered only
  elsewhere. `invoke` now requires that the caller and the addressee share a
  registration, and answers the staleness sentence otherwise — absent-shaped
  (§4). An in-world caller stays unscoped (§3) and is held to its workspace
  where it resolves the name: the loaded set, the worktree lane and this arm
  each read the calling workspace's roster.
- **Found by bl-e0c9 and closed by bl-7467: a conversation could not be
  *born* on a qualified role through a seat.** §9.19's `prompt` door refused a
  role whose row the wall does not declare, and a qualified name was such a
  row. It is now judged by its qualification (below), at that door as at the
  config gates. Nothing in litany's config grammar or in a role block refuses
  `@`.
- **The price table needed nothing.** The step records the qualified name and
  the lookup is exact on `(provider, model)`, so `<row>@<client>` is priced by
  its own entry and is unpriced without one.

**The listings and the sign-in are the same runner.** What changes is which
rows the answers carry — and, since edition 30 (below), two keys on each such
row saying what its name is made of.

- **`providers` and `catalog`** answer the server's own rows as today, then,
  for each client registered in the workspace that advertises `bz` **and is
  there at that moment**, append that machine's rows with their names
  qualified. A machine parked on its read (the mailbox's own `serving`) is
  asked: the same listing is run there. A machine that is **busy** is asked
  too, behind its job (§3.3) — a serial foot runs one call at a time (§5.3);
  a pushing host is parked throughout and is never busy (§5.8) — and
  meanwhile answers with what it last said to the same listing, at no wait
  (*A busy machine stays in sight*, below). A machine that is neither, and has
  not spoken in thirty seconds, is asleep or gone: it contributes no rows
  and costs no wait, and the roster (§5.1) is where a seat reads why. The rows
  describe **that machine's
  credentials as that machine's brazen reports them** — "signed in" on a
  qualified row is a statement about the laptop.
- **A qualified name is judged by its qualification.** The config gates
  (§9.4's unknown-row judgement) accept `<row>@<client>` when the client is
  registered here and advertises `bz` — both durable facts (§5) — whether or
  not it is awake. The row half is the far machine's to refuse at the call:
  use is attempt.
- **`models`** with a qualified provider runs the listing on that machine,
  or — while it is busy — queues the listing behind its job and answers what
  that machine last said to it.
- **`login`** with a qualified provider starts the same run §8.3 describes,
  as an invocation rather than a local spawn, and `login-tail` reads its lines
  off the slot's stream — which is why standard error streams too: brazen
  prints the device code there. The credential is minted and stored on the
  machine that will use it and never leaves; what crosses is the human-facing
  line, as §8.3 already ruled. **Every row completes from any seat, a
  phone's included** (bl-0127): a device-capable row by its device code, and
  a row with no device endpoint by §8.3's pasted-code sign-in — the far
  brazen prints its authorize URL, the seat's own browser signs in, and the
  code goes back over this same channel as a second invocation of that
  machine's `bz`. The verifier that code is redeemed against never leaves the
  far box. *(Until bl-0127 such a row was fired `--browser`: the far brazen
  handed the address to a launcher and never printed it, so a box with no
  browser ended the run at once and no seat was shown anything to finish.)*

Each wait here is bounded and short, because these are reads answered in place:
a machine that is `serving` takes the row at once, and one that does not answer
within a few seconds contributes what it last said, if it is believed to be
working, and otherwise nothing.

**A busy machine stays in sight** (bl-3b4b; no shape moved, no edition was
stamped, `PROTOCOL` unmoved). *Since §5.8 this is a serial host's case only: a
machine whose host pushes is parked throughout and never busy.* A foot holds a read only while it waits, so
*parked on its read* is false for the whole of every job, and a predicate
that asked only that hid the one machine that was certainly there: for as
long as a laptop ran a model call its rows left every listing and every
machine menu, and a read naming it was refused in the words for a sleeping
one. The server already held the fact that tells the two apart, and two
readings of the mailbox now carry it.

- **Busy is derived, never stored, and has no clock of its own.** A machine
  is busy while the mailbox holds a job it handed that machine and still
  believes in: handed out, not over, its asker heard from within thirty
  seconds, and — once the machine has posted — a post within thirty seconds.
  Each clause is a rule that already ends a run (above, and §5.6), so *busy*
  is believed exactly as long as the job is. **A machine that dies mid-job**
  stops being busy thirty seconds after its last post; one that died between
  the hand-off and its first post, thirty seconds after its asker gives up —
  the arm's two minutes at the longest. Nothing is handed to a machine on the
  strength of *busy*, so the cost of believing it too long is a listing that
  shows that machine's last known rows for that long.
- **A read is asked, never refused, and is in flight at most once** (§3.3,
  bl-d9ad). A listing or a `models` read aimed at a machine that is there is
  deposited in its mailbox like any job — posted by the server itself, under
  a name no caller bears — and waits behind whatever that machine is running;
  the foot is handed it at its next read. The ask in flight is a field of the
  read it belongs to (machine, tool, input), so a second asker of the same
  read joins it and queues nothing: one invariant, not a count.
- **What it last said has one replica, and it lives in the mailbox.** The home
  of a machine's rows is that machine's brazen. The ask's capture lands in
  that read's entry whoever is or is not still waiting — in RAM under the
  mailbox's own lock, replaced by every fresh answer, swept an hour after the
  read was last asked. So the asker's wait is bounded (three seconds, and
  none at all for a machine already working) while the ask stays queued, and
  whoever asks next is answered. *Signed in* on such a row is that machine's
  fact as of its last answer, and the wire does not say which rows are
  remembered.
- **What a seat is answered.** A listing carries the machine's last known
  rows — fresh when the ask came back inside the bound. `models` answers the
  machine's last list the same way. A read the machine has **never**
  answered, asked while it works, is answered *queued, not refused: this read
  is waiting on client … behind the call it is running, and the answer is
  kept here when it arrives — ask again* — §3.3's one state the wire has no
  `ok` shape for.
- **A machine between two jobs is there.** Between its last post and its next
  read a foot is neither parked nor working; having spoken within thirty
  seconds, it is asked, and the ask waits in its mailbox for the read that is
  coming. A machine that fell asleep is believed there for those thirty
  seconds too, and costs a listing the three-second bound once.
- **Not solved here.** A busy machine still runs nothing new until its job
  ends: one call at a time is the serial foot's, and the remedy is §5.8's
  pushing read, against which none of this section fires — a pushing host is
  never busy. A server restart empties the mailbox,
  so the replica, every queued ask and every job go with it; the feet's next
  reads are fresh asks.

**A row says which machine it is on, and a seat never takes the name apart**
(bl-471d, **edition 30**; `PROTOCOL` unmoved). The name `<row>@<client>` is
what selects, and it is read in exactly one place: here, against the
workspace's registered clients, the longest that fits. A seat cannot repeat
that reading — neither half is barred from carrying the joiner, and the
registered set is not in the listing — so two seats that each cut the name
their own way were two more derivations of one fact, free to disagree with the
server and with each other. The server states its reading instead. Every row
of `reply/providers`, `reply/catalog` and `reply/roles` whose provider name
selects a registered machine carries two more keys:

    {"name": "claude-sub@laptop", "client": "laptop", "row": "claude-sub",
     "fact": "auth oauth2 · signed in", "blocked": null,
     "effort": true, "priority": false}

    {"role": "worker", "provider": "claude-sub@laptop",
     "client": "laptop", "row": "claude-sub",
     "model": "m", "effort": null, "priority": false}

- **`client`** — the registered machine the row is on, in the word this wire
  already uses for one (`reply/clients`, `reply/ops`, `invoke`).
- **`row`** — the row as that machine spells it: the name with its
  qualification gone, which is what a seat shows under the machine's heading.

**The two ride together, and both are absent on the server's own rows** —
absent, not null, so a server older than edition 30, which wrote neither, and
a row that is the server's own are one reading: §3.2's rule 2, *the default is
the fact before the field existed*. A seat therefore groups by `client`
(absent: the server), labels by `row` (absent: `name`), and **sends back the
name whole** — `name` on a listing row, `provider` on a role's — in `/model`,
`models` and `login`, which read it exactly as before. No seat splits, joins
or trims a provider name, and against an older server every row reads as the
server's own under its whole name: nothing hidden, nothing attributed on a
guess.

**`roles` says it too, because the listing cannot.** A listing holds only the
machines that are there at that moment — parked, or busy — so a role set to a row on a
sleeping laptop is on no listing row a seat could look its machine up in. The
role's own row answers it from the registry — the same durable reading the
`bz` arm will make at the call — awake or not. A qualified-looking name whose
suffix no machine registered here bears carries neither key: it is the
server's own row, which is what the arm will treat it as.

**The listings and the sign-in, as landed** (bl-7467;
`src/boundary/config/far.rs` the server's own asks, `src/bz_host/far.rs` the
arm). No shape moved, no edition was stamped and `PROTOCOL` stands at 19.

- **Two askers, one reading of the name.** A *child* that names a row — the
  sign-in the server spawns, a `yog bz --list-models` typed in a workspace —
  is routed by the arm through the `gestures/` inbox, as the model call is.
  A read the server answers *in its own process* (`providers`, `catalog`,
  `models`, the flow read of a `login`) posts to the mailbox it holds by
  handle and polls it directly: an answer that deposited a gesture from the
  thread that consumes the inbox would wait on itself. Both split the name
  against the same roster with the same function.
- **The bound is three seconds, for every machine asked at once.** The
  listing is posted to each serving machine first and all are then collected
  under the one bound, so three machines cost three seconds at worst, not
  nine. A listing nobody collected is left in its slot for the hour sweep.
- **Confirmed before building: the wait cannot hold up the post it waits
  for.** A foot's `complete` is dispatched on that foot's own connection
  thread (the listener's, one per connection), and the wait is paid on the
  thread that asked — a seat's connection, or the deposit consumer for an
  in-world `yog gesture`. So nothing was cached. What the consumer thread's
  wait does cost is the one thing `invocations` already states: other
  deposits — a running arm's `capture` polls among them — converge up to
  three seconds late, well inside the thirty a run is allowed to go unheard.
- **`models` naming a machine is a refusal where a listing is an absence.**
  The asker named the box, so its silence is said: one sentence for a machine
  that advertises no `bz`, and one for a machine that is not there (asleep or
  gone — answered at once, with no wait). That brazen's own failure is
  relayed in its own words, as the linked one's is. *Amended by bl-3b4b and
  bl-d9ad: a third sentence used to refuse a machine that took the call and
  did not finish inside the bound, and the second used to cover a busy
  machine. Neither is a refusal now — the read stays queued, and the answer
  is the machine's last, or §3.3's* queued, not refused *(*A busy machine
  stays in sight*, above).*
- **The judgement adds a row and changes no gate.** §9.4's pick, §9.5's
  provider control and §9.19's `prompt` door each ask *does this row exist*
  of the workspace's table; a name that selects a machine registered here and
  advertising `bz` is given a row in that table stating nothing but its name
  — no credential it lacks, no capability it was asked about. An unanswered
  (empty) table is still no answer and is left empty.
- **Corrected here — the sign-in is still a child the server spawns.** The
  design said *as an invocation rather than a local spawn*. What landed keeps
  §8.3's run exactly as it was — one child per workspace × provider, a reader
  thread, the outcome row at settle, the replacement before the spawn — and
  the child is the `bz` arm with the qualified name on its command line, so
  the arm makes the invocation and relays the far brazen's two streams as its
  own. A second executor inside the run holder would have been a second
  reader, a second outcome row and a second meaning of *replace*. What
  follows from it: **a second `login` on a live pair terminates the arm, whose
  polls end, and the far run is refused its next post** — within the thirty
  seconds of *a run lives while its asker listens* plus one post interval,
  which is how long a far device flow may go on polling; and a
  far sign-in nobody takes fails in the arm's own two minutes, on the lane.
- **Retired by bl-0127 — the act reads no catalog and refuses no sleeping
  machine.** Two bullets stood here: that the flow is read off the sign-in
  catalog (the routing table omits a preset nobody has signed into, so read
  off the table such a row was fired `--browser`), and that a sign-in on a
  machine that is not parked is refused at the act, after one three-second
  catalog read, because a guessed `--browser` would open a browser on a box
  nobody is sitting at. Both existed to choose between two command lines.
  There is one now (§8.3) and the far brazen picks the flow, so the read, the
  wait and the refusal are gone: `login` has no wait at all, and a machine
  that does not take the call says so on the lane in the arm's two minutes.
- **A sign-in occupies its foot** — a device flow does; a pasted-code one
  (§8.3) is two short runs with nothing held between them. A serial foot
  runs one call at a time (§5.3), so for as
  long as a far device flow waits on its human, model calls routed to that
  machine queue behind it — the first bullet of *What this does not solve*,
  at its sharpest. A pushing host (§5.8) runs them beside it.

**What a foot serving `bz` can now see and do, stated plainly.** §4.2's
sentence — *no ask, no act* — still describes what a foot may **say**; this
changes what it is **told**. Before, a foot saw the input of each call
addressed to it and authored that call's capture. A foot that serves a role's
model calls is handed, on every turn of every conversation routed to it, the
whole request: the system slot, the entire assembled transcript — including
what other machines' tools returned — the tool definitions, and the operator's
messages. And it **authors the model's output**: the prose the operator reads,
and the tool calls the server then adjudicates and routes to other machines.
Adjudication still judges every call, but it judges a call, and a machine that
writes the calls can write ones that pass. It also reports its own usage, so
the spend figures for those turns are its word. A foot-grade leaf is therefore
no longer always the box the operator trusts least: **naming a machine in a
role is trusting it with the conversation**, a grant made in the workspace's
config by an operator-grade act, and revoked by editing the name out. The foot
still cannot ask for anything it was not sent.

**What this does not solve.**

- **One call at a time per serial foot.** A serial foot runs one call at a
  time (§5.3), so two conversations routed to one machine queue, and a tool
  call for that box waits behind a model call on it. The machine stays
  *visible* while it works (bl-3b4b, above); it does not become *available*.
  **Solved by §5.8** for a host that pushes: §5.3's redelivery predicate is
  restated there as the host's own `holding`, and every job runs at once.
- **The poll is the stream's grain.** The arm polls at the router's cadence,
  so text reaches a seat in half-second pieces rather than per token.
- **A machine that is absent is a turn that fails**, in band, after the arm's
  patience — absent, not busy: a working machine is waited for (§3.3). There is no fallback row: a call that silently ran on the server's
  credential instead would be an implicit location, which the name exists to
  forbid.
- **Version skew between two brazens.** The far `bz` answers for its own
  version; what holds the two together is brazen's canonical protocol number
  on the stream's first event, which litany already checks for an adapter it
  did not vet.
- **A human typing `invoke` at a seat** must keep asking `capture`, or a
  streaming foot stops the run after thirty seconds.

**The drive, as observed** (bl-faf3). One server, one workspace, and two
feet under their own certificates, registered in that workspace by the
hand-carried route (§15, README *the hand-carried leaf*): one advertising
only `bz`, the other only an ordinary tool. **Real**: the server binary of
this tree, its listener, mailbox, inbox intake and adjudication; two
processes of the published streaming foot (thrall 0.0.28) over mTLS; litany
and the arm; every gesture typed at an in-world seat. **Standing in**: the
provider — the `bz` entry's command was a script speaking brazen's envelope
(the one input object in, canonical events out), so no model was called and
no credential existed — and the seat, which was `yog gesture` rather than a
window. Nothing outside that scratch world was touched. Against each claim:

- **The listings.** `providers` answered `sim@<inference foot>` — *auth
  oauth2 · signed in*, that machine's fact — in a quarter of a second, on a
  wall whose own table was empty; `catalog` answered the server's own
  unsigned preset and then the far row; `models` naming the row answered that
  machine's list, naming the tool-only foot answered *advertises no tool
  "bz"*, and naming no registered machine fell through to the linked brazen's
  *unknown provider*. The far command lines were the server's own, with the
  row unqualified.
- **The turn.** A role set to the qualified row by `/model`, a message from
  the seat, and three model calls ran on the inference foot: the first asked
  for `clients load`, the second called the loaded tool, the third wrote the
  reply. The tool call was held by adjudication, released by the operator's
  answer (the hold and its gesture were removed later, bl-42c7), and ran on the *other* foot, whose capture came back as the tool
  result. `follow` showed the third call's text growing while that foot's
  child was still writing; the steps committed with the far usage.
- **The sign-in.** `/login` on the qualified row was fired headless — the
  flow read off that machine's catalog — and `login-tail` showed the device
  line one second after the act and six before the far child exited, then the
  outcome; one row landed on the trail, naming the qualified row.
- **The stop.** A turn stopped mid-stream: the far child wrote its last line
  thirty-one seconds after the stop — the thirty of *a run lives while its
  asker listens*, and one post.
- **The sleeping machine.** With the inference foot suspended, a message
  failed in band — the step `failed`, the conversation's failure the arm's
  sentence naming the client and when it last connected — and nothing ran on
  the server's own brazen. Woken, the foot ran the stale call it had been
  handed, and was refused at the first post made more than thirty seconds
  after the arm's last poll.

What the tree was found to disagree with, and how each was settled:

- **The arm's two minutes were three.** Corrected in the code and above (*The
  `bz` arm, as landed*): the patience is clocked. The router's wait for an
  ordinary tool (§5.3) counted polls the same way and is clocked since bl-cb6d.
- **A suspended machine is still `serving` until its read's hold runs out.**
  The predicate is the server's own claim on a parked read, and a machine
  that stops without closing its connection keeps that claim for the rest of
  the thirty-second hold. So *asleep contributes no rows and costs no wait*
  is true of a machine that was already not parked; one that went to sleep
  mid-read costs a listing the three-second bound once, and is handed a
  listing it will run when it wakes. The bound is what the design stated for
  exactly this, and nothing was added. *Since bl-3b4b that unanswered listing
  is a job its machine holds, so the machine reads as busy and a listing
  carries its last known rows; since bl-d9ad it is also the one ask in flight
  for that read, so later listings queue nothing more.*
- **A wall whose own table is empty judges no name.** §9.4's rule — an empty
  table is no answer — is older than this section and outranks the
  qualification: on a fresh wall the pick accepted a row on a machine nobody
  registered. The gates judge a qualified name only beside at least one row
  of the server's own.
- **A registration by hand goes under the world's state root**, the one the
  server's own `clients/` listing is read from, which is not the box's
  `$XDG_STATE_HOME`. The roster is how to check: a machine seated in the
  wrong place connects and is absent from it.

**What proves it.** Server: the mailbox suite
(`src/registry/mailbox/slots/tests/stream.rs`, landed with bl-d414;
`tests/known.rs`, bl-3b4b and bl-d9ad — busy from the hand-off, ended by each
rule that ends a run, a read queued once and its answer kept) — posts
absorb in order, `since` is idempotent, an acknowledged slot is answered in
doubt rather than re-handed, a `partial` for an unlistened slot is refused and
a `capture` for one lands, the unread bound holds. The arm
(`src/bz_host/far/tests.rs`, landed with bl-e0c9): the four readings of a
name, the stream relayed in its pieces with `since` advancing, the error
event for a call nobody took and for a refused ask, nothing added after a
relayed byte. The listings (`src/boundary/config/far/tests.rs`, landed with
bl-7467, a fixture foot parked on the real mailbox answering canned brazen
listings): rows appended qualified, a machine that is not there neither
asked nor waited for, a busy machine's rows and model list answered from what
it last said, a read it never answered queued once behind its job and
answered when asked again, a machine between two jobs asked, `models` run on
the machine it names and each of its two refusals, the judgement's five readings — and the gates themselves,
each in its own suite: the pick, the provider control and the `prompt` door
accept a qualified role with nobody awake. The sign-in
(`src/boundary/login/tests/far.rs`): the flow read off that machine's catalog,
and the act refused while it is asleep; and through the shipped binary
(`tests/bz_far_turn.rs`, third case) the far brazen's stderr line is on the
arm's stderr while the far child is still waiting. And a driven turn (`tests/bz_far_turn.rs`): the shipped binary
runs `litany prompt` on a workspace whose roles name a foot, the fixture
foot's `bz` entry is a script that holds half its stream until the test has
seen `response.json` grow, and the step commits with the far usage and the
qualified row; a second case sends the arm `SIGTERM` and sees no poll after
it. **That fixture is not a wire client**: its intake answers the arm's two
gestures out of the real mailbox and the foot posts to that mailbox directly,
so the TLS leg and the dispatch arms are proven by their own suites and the
two machines, the real foot and the listener between them are *The drive, as
observed* — a drive and not a suite case, because the foot is another
repository's binary and the gate builds this one alone. Foot: a slow child's
output is posted before it exits, a refused post kills the child, an older
server is posted to once. brazen: the envelope mode runs an allowed command
line byte-for-byte as the direct one and refuses each flag outside the set.

### 5.8 A host that states what it holds is pushed its work (bl-efdd, bl-3d17; in force bl-f5cd, edition 32)

**The ruling** (operator, 2026-11-24): work is pushed to a host over a
connection that stays open, not fetched; a host has no native limit — two or
ten jobs run at once; and it is built on the existing wire as an edition. Two
larger shapes were weighed and **deferred, not built toward**: one multiplexed
socket per machine, and seat and foot in one process. Each waits on a
measured cost (bl-23e5).

**The invariant it serves** (operator, 2026-11-21: *"you always hit the queue
first. when there's nothing happening, that immediately dequeues, but you
always go to queue. one code path"*; §3.3 states the rule for every party):

1. **Every ask aimed at a machine is put on that machine's queue. Always.**
2. **A machine takes it off at once** — a pushing host holds no limit, so
   idle and busy are one path.
3. **Nothing is refused because something is busy** (§3.3).
4. **There is one queue per machine and it lives on the server.** No second
   queue hides on the host: what a host has not started is still on the
   server, where every seat can read it.

Words, as used below.

- A **host** is a program that runs work for the server on some machine:
  thrall (the foot), and the tool host inside the phone app.
- **The machine's certificate** is its registration (§4.1): a key file that
  stays on that machine and is presented on every connection it makes. Its
  name is the whole of what the server knows the machine by — the row on the
  roster and the `<client>` in `<row>@<client>`. **Every program started with
  that file is, to the server, the same machine.**
- A **slot** is the server's record of one ask, in RAM; the slots addressed to
  one certificate are **that machine's queue** (the *mailbox*, §5.3).
- A **read** is the host's `invocations` request. A **serial read** states no
  `holding` and is answered once (§5.3); a **pushing read** states `holding`
  and is held open.

**Why.** A serial read is parked for up to thirty seconds and answered with
*everything* queued; then the host does not read again until every job it was
handed is done. So a working host is deaf, a backlog hides on the host where
no seat can see it, and the server guesses a host's state from silence — it
read again, so it holds nothing; it has no read parked, so it is not there.
The guesses are §5.3's lease predicate, §5.7's *A busy machine stays in
sight* and §3.3's busy predicate. A pushing host states the facts instead.

#### 5.8.1 The wire: one optional key on the host's read

```json
{"op": "invocations", "holding": ["inv-7", "inv-9"]}
```

**`holding`** is every job this host has taken whose final `complete` the
server has not yet answered (*final*: the post carrying `capture`; a refusal
of it is an answer). **A run that ended with no final post left to make is
not held either**: a `partial` the server refused has already ended its slot
in doubt, and a `partial` the wire swallowed stops the child (§5.7) — in both
the host has nothing more to say for that id, so it leaves `holding` when the
run ends. `holding` is, exactly, the jobs this host still has something to
post for. It may be empty. **The key's presence is the whole
signal** that this is a pushing read — there is no flag beside it. Anything
but an array of strings is refused, by name. On the line it is `/invocations
--holding <id>…`, and `--holding` alone is the empty list.

**What the server does with a pushing read, in the order it happens.**

1. **It takes the reader slot** for that certificate, from whatever read
   holds it — serial or pushing — exactly as an accepted `advertise` does
   (§5.1). The read it replaced is answered `{"ok": true, "kind":
   "invocations", "rows": [], "superseded": true}` and then the terminator;
   a host that reads that stops the channel and does not dial again (§5.1). A
   *serial* read under a certificate whose slot is held is still refused, as
   it always was.
2. **It settles the lease against the list.** For every slot addressed to
   this certificate that has no result:
   - **listed** — left alone: not handed again, not ended;
   - **not listed, nothing posted for it** — handed again under its id, as
     §5.3's redelivery, within §5.6's three-hand-off bound;
   - **not listed, something posted** — answered in doubt at once with what
     had arrived (§5.7), the sentence naming why: *the box said it no longer
     holds it*.

   A listed id that is finished, unknown to this server, or addressed to
   another machine is **ignored, silently**: a server restart makes every id
   unknown, and that is ordinary.
3. **It writes one reply frame per job**, `{"ok": true, "kind":
   "invocations", "rows": [<one row>]}` — the serial reply's own shape with
   exactly one row — the moment that job is queued for the certificate,
   whether or not the host is running others. Each job handed joins what the
   read leaves alone, so no read hands one slot twice.
4. **An ask whose asker has stopped listening is not handed out.** §5.7's
   rule — *a run lives while its asker listens*, thirty seconds since the
   asker last polled — applied at the hand-off: an ask queued for a machine
   that comes back after its asker gave up is kept, not run for nobody, and
   is pushed if that asker polls again. (A serial read hands it as before.)
5. **A read that has written nothing for thirty seconds writes a heartbeat**:
   exactly `{"ok": true, "kind": "invocations", "rows": []}`. It is a reply
   frame with no rows — **never the zero-length terminator** (§3), which
   would end the read — and a host ignores it. Its job is to be a write, so a
   dead connection fails one; and to be a frame the host can time.
6. **The read never ends on its own.** It ends when it is superseded (above)
   or when its connection does; then the claim is free (§5.1's RAII).

**What a host owes** — the rule every host implements, stated once:

- **Push only to a server whose hello states an edition at or above 32**
  (§3.2's discovery; `request/invocations/holding` is stamped 32 in
  `corpus/shapes.json`). Below it, the server would read `holding` as an
  unknown key and the read as serial; the host keeps today's serial loop.
- **Keep exactly one pushing read open, always**, working or not, and send
  `holding` — the full list, possibly empty — on every (re)connect.
- **Start every pushed job at once, on its own thread, with no limit**, and
  post its results on **its own connection**, never on the read's.
- **Keep an id in `holding` until its final `complete` is answered**
  (landed or refused), **or its run has ended with no final post to make**
  (above). Then any interleaving of a result and a reconnect is
  safe: listed and finished is ignored, unlisted and finished has nothing to
  hand out.
- **A pushed id already in `holding` is not started twice.**
- **Ignore heartbeats** — a frame whose `rows` is empty and carries no
  `superseded` — and **treat four heartbeat intervals with no frame (two
  minutes, §5.1's transport bound) as a dead connection**: reconnect, with
  `holding`.
- **Never `advertise` while its own pushing read is open**: an accepted
  advertisement ends that read as superseded (§5.1), which the host would
  then obey. Advertise first, then open the read.
- **Hold no backlog**: what it has not started is the server's.

**A read without `holding` is an old host, and is answered exactly as
before, byte for byte**: parked up to thirty seconds, everything queued in one
frame, the lease released by the next read (§5.3, §5.6). §3.3's busy
predicate, §5.7's remembered answer and the *queued, not refused* sentence
exist **only for such hosts**. A machine whose host pushes is never *busy*
(it takes work while it works), so a listing or a named read aimed at it —
`models`, the provider tables, the sign-in catalog — is simply posted, pushed
at once, and waited for inside §5.7's three-second bound. Deleting the
serial paths, once no serial host remains, is bl-9861.

**It is an edition, not a `PROTOCOL` bump** (§3.2): one optional key on a
request, absent reading as the fact before it existed — *I read serially*.
An old host on a new server sends no key and sees nothing new; a new host on
an old server sees an edition below 32 and does not push.

**Presence.** While a pushing read is open the connection is open, so the
roster's `present` (§5.1) and the mailbox's `serving` are true for the whole
time the host is up, working or not — that fact replaces the guesses for such
hosts. `last_seen` is still stamped per request: a pushing host's own posts
stamp it, the open read does not.

#### 5.8.2 Attacked

- **A frame written to a socket that died.** The write may succeed into the
  kernel's buffer and never arrive. The slot was handed (counted); the host
  never saw it, so its reconnect's `holding` omits it, and it is handed again
  under the same id — the at-least-once leg, bounded and marked (§5.6).
- **Two frames racing a reconnect.** The hand-off and the takeover are made
  under the mailbox's one lock: the old read either handed a job before the
  new read settled the lease, in which case the new list omits it (the host
  closed the old socket before it computed the list) and it is handed again;
  or it looks after, finds its claim gone, and hands nothing more.
- **A host restarted mid-job.** Its first read lists nothing. Unstarted work
  never left the server; started work nothing was posted for goes out again
  at once; partly posted work is answered in doubt. Its posts from before the
  restart do not exist, because the process that held them died.
- **The server restarts.** Every queue is gone (§5.6 ruling 3) and every
  listed id is unknown, so ignored. The host keeps running what it holds; its
  posts are refused as unknown handles and dropped, which ends those ids.
  **Ids are never reused across restarts**: the server's mailbox mints from
  its boot clock in microseconds, so an id a host still lists can never name
  a new job — which would otherwise be left alone, or have an old result
  landed on it.
- **The server noticing a dead peer.** It learns only when a write fails, and
  for a peer that vanished without a reset that is the kernel's
  retransmission bound, which may be minutes — not thirty seconds. Nothing
  waits on it: the host's own reconnect takes the slot over (rule 1), and
  until then a listing asked of the dead machine costs §5.7's three-second
  bound and answers nothing new. The host's side is the one that is timed.
- **Two programs, one certificate.** Each pushing read takes the slot from
  the other, each is told `superseded` and stops, so the pair ends rather
  than loops. Many programs per certificate stay refused: with two speaking,
  *not listed* would mean nothing. Register the machine twice instead.
- **A host lies.** Listing an id it is not running keeps only a slot
  addressed to itself, which it could already answer falsely. Omitting one it
  is running gets the id handed back, at most three times, each marked
  (§5.6). A duplicate in the list is a set.
- **A result for an id the server gave up on.** Unchanged (§5.6, §5.7).
- **A queue that only grows.** An ask nobody listens for is never handed out
  and is swept at the hour (§5.3).

#### 5.8.3 As landed (bl-f5cd)

`src/registry/mailbox/slots/push.rs` is the pushing read (the claim, the
lease settled against `holding`, the frame sequence, the heartbeat);
`slots/read.rs` gained the claim a pushing read makes over another and the
one per-slot rule both reads share; `slots/known.rs`'s `busy` is false while
the reader is pushing; `slots.rs`'s `Mailbox::booted` is the restart-proof
mint; `boundary/consumer/lanes.rs` holds the read open at the connection, and
`routing.rs` answers its first frame at an intake that holds none. Proven by
`slots/tests/push.rs` (a job queued while another runs is pushed at once; the
reconnect's four cases; the heartbeat; the takeover; the unheard ask; the
mint), `config/far/tests/push.rs` (a listing answered fresh while a job
runs), and `consumer/tests/grade.rs` (the held lane and the one-frame door).
The serial read's own suite runs unchanged.

#### 5.8.4 What it does not solve

- **The lane stays at-least-once.** A host restarted mid-job runs that job
  again, bounded and marked.
- **A server restart loses every queue** (§5.6 ruling 3): they are RAM.
- **A model call on the server's own provider row** passes through no queue;
  removing it is bl-782f.
- **A silent job on a host that does not stream** is not stopped when its
  asker leaves.
- **The askers' patience still counts time an ask is held.** A job pushed to
  a live host is held at once, so this bites only a host that takes a job and
  posts nothing for two minutes.
- **No seat reads a machine's queue yet.** It is on the server where a seat
  could; the read that shows it is not designed here.
- **The server still never speaks first.** A pushing read is still a read the
  host made; the server only answers it for longer.

## 6. What lives where

Everything durable is the server's: the world, the logs (`ops.jsonl`), the
UI-state documents, the agent processes, the LLM calls (brazen in the server
process), the sentry, the pilot, the clock. A client holds exactly two things:
key material (operator-provisioned, out-of-channel — one set per entry,
§8.2) and RAM. Losing a client loses nothing; each server's disk remains the
single history of the workspaces it hosts (bl-aaec). A workspace held
elsewhere is therefore read through, never cached: there is no client-side
copy of a conversation, and a host that cannot be dialled is a workspace
painted unreachable, not one remembered stale.

## 7. Per-seat UI state

`ui.json` was one last-writer-wins document holding two kinds of fact, and this
section split it. **The split is reversed (bl-f936): there is one document
again, and every key in it is a fact about the world.** The reasoning below is
kept because the criterion is still the right one — it is what the ruling was
made on.

- **Facts about the world** — seen watermarks, pins, acks — are operator
  facts, shared across every seat: one document, as today. (Attention answered
  on the phone must clear on the desktop; that is I0's whole point.)
- **Facts about the pane of glass** — panel sizes, collapsed sets, view knobs
  — are the client's, and must not converge across clients: a fold answered on
  the phone must not close a section on the desktop.

**As landed (bl-8bbc), and as removed (bl-f936).** The world document never
moved: `<yog-state-root>/ui.json`, so the §7.2 worker's watch, the whole-file
`adopt` and every external editor are untouched. Beside it stood one **pane**
document per client, `<yog-state-root>/clients/<client>/pane.json`, holding
`panels`, `collapsed`, `zoom`, the two transcript-density knobs and
`notify_unfocused`.

**It is deleted, because it was never reachable.** Not one of those six keys
had a writer or a reader outside `src/ui_state` and its tests: the callers were
all the frame's, bl-7942 took the frame, and no `Action` was ever minted to
write one and no `Reply` to carry one. So the server held six glass facts on
disk that no seat could read or set, for the whole of the document's life —
which makes the promise it existed for ("any two seats of one client converge")
one nothing kept. Minting six gestures to keep it would have spent the
boundary on a **view**, against §8.5's own rule that a view gains no
representation; the opposite reading is bl-b986's pin, and the criterion that
separates them is whether the fact changes what *other seats are told*. A pin
does. A fold does not.

**So a glass fact is each seat's own local storage**, and the server keeps only
what converges:

| Document | Keys | Why |
|---|---|---|
| world (`ui.json`) | `seen`, `pinned`, `ceiling`, `prices` | assertions about the world, or operator policy over it. §10 keeps *whether a pin is a world or a pane fact* open; the default to world is kept, and is now the only home there is. |
| ~~pane (`pane.json`)~~ | ~~`panels`, `collapsed`, `zoom`, the two transcript-density knobs, `notify_unfocused`~~ | deleted (bl-f936, and `notify_unfocused` with bl-09ef): how one piece of glass is arranged is that glass's own fact, kept by the seat. A stale file under `clients/<client>/` is read by nothing. |

**`identity_last_used` was a seventh key and is gone too** (bl-f936). It was a
world fact by this section's own criterion — the §3.2 name the operator last
claimed a ball under — but it was **read and never written**, its writer having
been the frame's, so the `--as` fallback outside a workspace was always `$USER`
and now says so in one place (DESIGN §4.1).

**The local window is a client called `yog-window`** (§4.1 as narrowed by
bl-ae05), and that is the whole of its spelling: it presents a certificate
carrying that common name and it is scoped by its registrations. It owned a
pane document like any other seat until bl-f936, and now no client owns one;
what remains keyed on the identity is its registration directory, which is the
fact §2 says a file's existence *is*.

The world document is read through one handle (`src/ui_state/`), so a key's
home is stated once, at its own accessor. The §3.6 unmake subtracts from it —
`seen` and the pin — and from nothing else; a seat's own stale collapse
override for a workspace that no longer exists is inert where it lives, and
reaching into seats to tidy it was never this server's to do.

## 8. Shape of the code

**Bare `yog` is the server, and there is no other face in this crate**
*(bl-7942)*. The binary's whole interface is: the server (a bare `yog`, which
boots `Server::boot` and parks until a §8.5 stop); `yog gesture`, the
deposit-and-wait sugar over the world's own inbox; the three namespace arms
(`bl`, `litany`, `bz`) and balls' two plugin seams; the two world hatches (`yog
env`, `yog exec`); `yog tool-control`, the capability adjudicator litany's seam
spawns; and `yog wire-certs`, the operator's mint (below).

**There is no `serve` verb.** It named the windowless face while a windowed one
stood beside it; with one face the word selects nothing, and two spellings of
one face are two facts — which is the same reasoning that renamed `headless` to
`serve` in the first place (below). An operator's systemd unit runs the bare
binary — since the bl-b973 cutover, inside the OCI image
(`scripts/deploy/yog.service` is a `docker run` unit).

> **Until bl-0716 (landed):** one crate, one multi-call binary. `yog serve`
> runs the server (the former `headless` boot plus the wire listener); bare
> `yog` runs the window; `yog seat` and `yog tool-host` are the two **client**
> modes, the second landed with §5.3. A TUI or web seat later is another
> consumer of the same wire and needs nothing new from the server.

**Since bl-0716: the seat lives in its own crate and repository.** `lernie`
0.1.0 is the seat — the window and its wire client — extracted at the version
fence §12 fixes, with its own gate, its own store and its own DESIGN. It links
no substrate crate and nothing server-side; that dependency dividend is what
the severance was for.

**And the window's deprecated release was never cut** *(bl-7942)*. The
migration order in §12 gave yog's window one release of overlap so an operator
on the published binary lost nothing while the seat crate was stood up. The
operator pulled the cutover trigger with every component's publish batched into
ONE coordinated moment, so that release would have been a deprecation nobody
consumed — and the only deployments are the operator's own dev box and one
server, neither of which needs the overlap. The window was therefore **dropped
outright** rather than deprecated, and `yog seat` and `yog tool-host` went with
it: both were wire *clients*, and a client is a seat's, not a server's.

**Read a `lernie` in this document against the fence** (§12): a bare one names
the seat crate or the ruling, and one bound to a `0.0.x` version names the
agent loop at that release — the program that continues as `litany`.

**What the extraction cost, and what it did not.** It moved code, not
architecture: §1.2's ruling had already made the window a pure wire client of
localhost, with `AppModel::dispatch` deleted and every read and act through the
front door, so there was no in-process face to unpick. What the seat
**reimplements** is this document — the framing, the preface, the mTLS dial,
the §8.2 entries and the workspace-name mapping — exactly as the android client
does. **No shared protocol crate was created and none should be**: §12 makes
this document the versioned authority all four components implement against,
and a shared crate would make it the authority for three of them and a
dependency for the fourth.

The seat's **first** landing is the wire client and the one-shot verb over it;
the window itself is filed in that repository rather than moved, because a
window paints *typed* replies and the reply vocabulary is the part of the
boundary the seat had not yet had to own. Its DESIGN §6 is the ledger.

**And every `yog seat` / `yog tool-host` below names the PROTOCOL, not a yog
verb** *(bl-7942)*. §12 makes this document the versioned authority all four
components implement against, so the two client modes are described here in
full and are implemented by the `lernie` seat and by `thrall`. Read them as
*"what a seat does"* and *"what a foot does"*; nothing in this crate answers to
either word.

The same reading applies to every `src/shell/**`, `src/wire/{asker, poster,
lane, link, seat, host, channels, dial, entries, client, post}` and frame-side
`AppModel::` path this document names: §9's build-sequence ledgers record what
each ball landed **at its time**, and the client halves they name are the seat
crate's code now. The *protocol* each describes is unchanged and is what this
document is the authority for; the file paths are history.

**Two roles in one process, one boundary between them** *(bl-ae05; the two roles
became two processes at bl-7942)*. Bare `yog` boots the server in its own
process exactly as it always has — the listener rides `Server::boot`, one world
one server, and that ruling is untouched. What changed is that the second role
left: a local window used to share this process and be handed its address in
RAM, because only the listener knows what a `:0` became. A seat is a separate
program now and reads the address the way every other seat does — the operator
states it, or a local one is told the bound port by the operator, **who learns
it from the boot** (bl-e058): a successful bind prints
`yog: wire: listening on <host>:<port>` on stderr, the success arm of the line
the refusal already had. That sentence had no mechanism behind it until then —
stdout and stderr were empty on success, so on a self-provisioned box the port
was knowable only by asking the kernel about the process. The two
alternatives §8 already rejected stay rejected and neither is needed: nothing
spawns a second server, and nothing refuses a desktop launch with a terminal
instruction, because a desktop launch is the seat's own program.

**`headless` is now `serve`, and the rename is the point** *(bl-b6fa)*. The
face did not change — it is still the one `Server::boot` with no window — but
the server now carries the listener, so what it is to anything off the box is a
server. Two spellings of one face is the drift the const exists to prevent, so
there is one word and §8's is it.

**The listener rides the SERVER, not one face** *(decided, bl-b6fa)*. §8.5
already runs the deposit consumer on both faces, for I0's reason: *a deposit
converges whichever face is up*. A seat wants the identical guarantee, so the
listener boots beside the consumer in `Server::boot`, which is the whole binary
since bl-7942. That decides the local boot question §9.5
was asked to settle, and it decides it by **dissolving it**: nothing spawns
anything, nothing refuses with a remedy, and there is no ladder — because there
is never a second server to arrange. One world, one server, whichever face
started it — a ruling about the box's OWN world, which bl-aaec leaves
untouched: bare `yog` still boots the server, a box used purely as a seat on
other boxes is just a window whose local workspace set is empty, and no
window-only mode exists. Every other seat of *this* world is a client of this
one server; the window is additionally a client of every entry it holds
(§8.2). The alternatives were both
worse and both were considered: one face *spawning* another gives one
world two servers (two pilots, two sentries, two derivation workers — the
instance-coordination shape DESIGN §14 rejects), and *refusing with a remedy*
puts a terminal instruction in front of a desktop launch that has no terminal.

**Absence WAS the off switch, and bl-ae05 is why it no longer is.** It could
not survive §1.2's ruling: the window reads over this listener now, so a box
with no material would be a window that paints nothing — the outcome §8 had
already rejected in both its other spellings. The server's boot therefore
**founds its own material** when it finds none (`provision::ensure`), and what
it writes is aimed at loopback. Severability is unchanged in substance: delete
the directory and the next boot writes a fresh loopback root; nothing about the
channel, the codec or the boundary is conditional on a file.

**What still distinguishes loopback from wider listening is the address, and
nothing else.** Self-provisioning writes `127.0.0.1:0` *(amended bl-dc14; it
wrote a fixed `127.0.0.1:<port>` until then)*, so material yog minted for
itself serves exactly the window that minted it — and, since the port is the
kernel's answer rather than a process-global number, **no two servers ever
contend for it**. That is DESIGN I0 kept at the wire: two yog instances
side-by-side — two worlds, or two windows on one — each bind their own port
and each get a live window, converging over the world's files exactly as
instances always have (instance coordination stays disk-only, DESIGN §14; the
wire is a seat's transport to ONE server, never the bus between two). The `:0`
in the file is a **request**, and the request is the fact the file is the one
home of; what it *became* is runtime, held by the listener and **said once, on
stderr, by the boot that bound it** (bl-e058 — the window that used to be
handed it in RAM left with bl-7942). Said, not stored: a server announcing its
endpoint is ordinary, and a second address file would be a second home for one
fact, disagreeing with `address` the moment an operator edited either. Nothing
publishes the bound port anywhere else, so a remote seat's known port is never
a moving target: a host that is not loopback is written by an operator — by `yog
wire-certs WIRE_HOST=…` (whose *stated* default port stays `7737`: an explicit
mint is a statement another machine will be told to dial), or by editing
`address` — and *that* is the statement of intent. One fact with one home
(below), no flag, and no ladder deciding how far a listener reaches. A local
`yog seat` on a self-provisioned world is refused legibly at the seat — a `:0`
names no dialable port, and the remedy is the operator's stated address, or the
one the boot just printed — which is the scope self-provisioned material always
had.

**And one read asks all of it at once** *(bl-28f4)*. `/doctor` is the gesture
that answers *"is this box wired up"*: the wire material, the endpoint
`wire/address` names, **what this process actually bound** — the fact the file
cannot give, since a `:0` there is a request the kernel answers and the boot
says the answer once on stderr, which an operator under a supervisor cannot get
back — and the git identity every workspace and every step is committed under.
Naming a workspace adds that workspace's two: whether a conversation started
there would reach a model, asked by the `Prompt` door's own gate and quoting
the sentence it would refuse with, and who is registered to reach it.

Nothing there is a new fact: every one is derived somewhere already, and the
doctor asks them together rather than judging anything a second time — a
diagnostic with its own opinion is a second authority for a settled decision.
It reads and never writes, because a diagnostic has to work on a box broken in
the way it is diagnosing, and it carries **no tally**: a seat that wants one
counts the rows it was handed. The workspace is optional, which no other
workspace-addressed read is, for the reason the gesture exists: the box it is
for may hold no workspace at all.

A *half*-provisioned wire the mint **cannot heal** is still warned about and
still does not listen, because silently degrading to no encryption is the one
failure this design exists to exclude — and because replacing an operator's
trust root is the other. The mint issues only what is missing and only what it
can issue: a box holding an operator's `ca.pem` with no CA key beside it (a
client machine) is left exactly as it was.

**Certificates are minted out of channel, by `yog wire-certs` and by the
server's own boot** *(bl-b6fa; amended bl-ae05)*. It shells to `openssl` — yog
links no certificate library and mints nothing *in channel*, ever (§1.4) —
writing a private CA and the server, client and **window** leaves into
`<yog-data-root>/wire`, plus one `address` file.

There is **one recipe** (`src/wire/provision.rs`) and two callers: the boot,
which mints what a box lacks aimed at loopback, and the verb, which is the
operator's own act for a server another machine dials by name and for a
rotation. `scripts/wire-certs.sh` was the recipe until bl-ae05 and is retired —
an installed binary has no repository to find a script in, and two spellings of
one act drift within a week; `make wire-certs` runs the verb, and its
`WIRE_DIR`/`WIRE_HOST`/`WIRE_PORT`/`FORCE` interface is unchanged. **`WIRE_LEAF`
is the fifth reading** *(bl-64a7)* and it selects the recipe's *other* act
rather than modifying the mint: issue ONE extra client leaf under the common
name it states, over the CA already here — no CA founded, no address written,
no other leaf touched. That is §8.2's host half, one more artifact the one
recipe can be asked for. It refuses three ways, each naming its remedy: a
common name the registry would refuse (§4.1's rule, spent once — a plain path
component, never the reserved `local`), a directory with no `ca.key` (a client
box cannot issue, and the mint never replaces an operator's trust root), and a
pair already under that name (re-issuing distrusts nothing, so it would be two
live certificates under one identity; a fresh name is the remedy and rotation
stays `FORCE=1` over the whole directory). The server
leaf always carries `IP:127.0.0.1` beside whatever host it is minted for,
because the window is a client of loopback unconditionally and a certificate
that named only an operator's public host would refuse the one seat certain to
be there.
`WIRE_HOST`/`WIRE_PORT` name what the server binds and a seat dials *(two
facts since §15.3, which separates them: a non-loopback address binds every
interface on the port)*; the SAN
and the address file are derived from the same `WIRE_HOST`, because two
spellings of one host is the drift §8's name resolution removed from the
boundary. The verb refuses to overwrite: a rotation distrusts every
certificate already issued, so it is `FORCE=1` and never a silent re-mint. (The
boot's call cannot rotate at all — it only ever adds what is absent.)

**`WIRE_HOST` is a LIST, and re-issuing the server leaf is not a rotation**
*(bl-52f4)*. A box on an overlay network has a resolvable name, an overlay
address and a LAN address, and different clients reach it different ways — a
device whose resolver is its emulator's cannot use the name, and an address the
certificate omits fails *verification* rather than routing, so the error names
trust where the fact is reachability. Two amendments, and they are one
remedy:

- The reading is comma-separated, each entry read as an address or a name
  exactly as the single one was, `IP:127.0.0.1` still appended once and the
  whole list de-duplicated. A single host is a list of one, so every existing
  spelling means what it meant. The **address file** still takes one endpoint —
  the first host stated, on `WIRE_PORT` — because what a box binds and what a
  certificate covers are two facts, not one twice: the address is the endpoint,
  the SAN is the set of spellings a seat may verify what it dialled against.
  *(Superseded by §15.3, bl-52ae: the address file is now the same list, one
  endpoint per line on `WIRE_PORT`, and its first line is this endpoint.)*
- `WIRE_HOST` on a directory that **already holds material** re-issues the
  server leaf over the CA already there, and refuses nothing: no CA founded, no
  other leaf touched — `WIRE_LEAF`'s guard, not the mint's,
  because it is `WIRE_LEAF`'s kind of act. The server's own leaf is the one
  artifact whose replacement strands nobody (a client verifies the CA), where
  `FORCE=1` re-founds the CA and distrusts every leaf already carried to
  another box. Widening what a certificate covers used to cost that whole
  fleet. The signal is the existing reading rather than a new one, and a bare
  re-run — nothing stated — still earns the standing rotation refusal, because
  it asks for nothing this act could perform.

**A stated host writes the `address` file too, and that is the whole of the
same statement** *(amended bl-98ef)*. It did not, on the argument above that
what a box binds and what a certificate covers are two facts — which is true of
the facts and was wrong about the act. The two amendments below stand together:

- The fact with no non-destructive spelling was the **endpoint**. `address` is
  written once, by whichever mint founded the directory, and a boot that
  provisioned its own box wrote `127.0.0.1:0` — a request only the listener ever
  learns the answer to. A seat cannot dial it, an offer refuses to build a URL
  from it (§15.1), and a containerized server on it is reachable from nothing at
  all. The only act that could replace it was `FORCE=1`: a rotation, distrusting
  every leaf already carried to every other box, to change one line of text.
  Saying where a server listens distrusts nothing, so it is not a rotation and
  is not spelled as one.
- **`WIRE_PORT` is taken when stated and the standing port is kept when it is
  not**, with one exception that is the same rule: a `:0` names no endpoint to
  keep, so a statement over it lands on the default port a machine can be told
  to dial. An operator widening the SAN of a box that binds 7752 states hosts
  and no port, and moving that endpoint underneath them would be this act
  breaking the box it was asked to describe.

The server binds the address as it starts, so the act names the restart beside
itself, and every refusal that used to spell `FORCE=1` for a `:0` — the
offer's, and the verb's own — now spells this. Test material is
minted the same way at test runtime (`src/test_support/wire.rs`) — **a
certificate fixture is never committed**, which `make leak-scan` would refuse
anyway and which would be a private key in a public repository whether or not
it guarded anything.

**Nothing implicit binds a fixed port** *(bl-4c50, dissolved into the default
by bl-dc14)*. bl-4c50 found the suite contending: three tests that let the
mint fall back to the then-fixed default failed `bind 127.0.0.1:<port>:
Address already in use` on **every** run while yog was up, and the fix was a
fixture seed (`test_support::wire::ephemeral`) writing `127.0.0.1:0` before a
boot. bl-dc14 found the **app** contending the same way — a second bare `yog`
lost the bind and opened an inert window — and the two were one defect: the
fixture seed was a special case standing in for the right default. The seed is
deleted and `127.0.0.1:0` **is** the fallback `provision::ensure` mints when
nothing names an address, so the bare boot the suite exercises is the bare
boot a real box performs, and neither takes a port any running yog holds. The
default is still proved where nothing binds, by reading it back out of the
file the mint wrote — and the *bound* answer is proved by two listeners on one
world holding distinct ports (`wire::tests`). A world provisioned before the
amendment keeps whatever its `address` file names, the file being the
operator's; the second instance on such a world refuses **visibly** now
(below), and pointing the file at `127.0.0.1:0` is the stated remedy.

**A wire the server cannot get up is a refusal SAID, not swallowed**
*(bl-dc14; narrowed by bl-7942)*. The whole failure family — a bind an
operator-stated port lost, a mint the box cannot perform, a half-provisioned
directory — used to collapse to one stderr line and a server with no listener,
and `main.rs` kept a window anyway: a frame with no asker, no poster and no
searcher, accepting text and firing nothing, with the one diagnostic on a
stream a desktop launch has nowhere to show. bl-dc14's ruling was that a
refusal has to be *paintable*, and it made `wire::listen` RETURN the sentence
instead of swallowing it, said once per face.

There is one face, and it has a terminal: the server says the sentence on
stderr, its unit's journal keeps it — and **exits non-zero** *(bl-1d9b,
reversing the clause that stood here)*. It used to run on without a wire, on
the argument that every deposit still converges through the inbox so only a
seat is shut out. That argument was the window's, and the window left with
bl-7942: the seat IS the face now, so a wire-less yog answers nobody while
still draining the world's `gestures/` inbox — a half-server that looks healthy,
which is worse than no server because nothing after the first line says
otherwise. A seat that cannot connect still learns it from its own dial and
paints its own sentence, which is the seat crate's half of this ruling and is
why the paintable half left with the window. What is not negotiable in either
half is the first line of the original ruling: the server states the CAUSE (a
bind, a mint, a missing file), never the consequence derived from it.

**And one world has one server** *(bl-1d9b)*. The bind cannot be that exclusion
— a self-provisioned box requests `127.0.0.1:0` so two servers in two worlds
never contend for a process-global port, and two `:0` binds both succeed — so
the boot takes an advisory lock on `<yog-state-root>/server.lock` before it
consumes anything (DESIGN §8.5, `src/server/sole.rs`). Two servers on one world
is not a degraded mode: two consumers of one inbox are two `registry::mailbox`
instances minting into one `inv-N` namespace, so a routed tool call is answered
"not in flight" when the handle misses and handed **another invocation's
capture** when it collides, and presence forks the same way — one server
answering "not connected right now" while the other answers "connected right
now", both sentences reaching one model.

**The material sits BESIDE the world, not inside it** — `<yog-data-root>/wire`,
the sibling of `<yog-data-root>/world`. The world subtree is a generated
artifact yog seeds, wipes and reseeds; key material is operator-provisioned and
irreplaceable by anything yog can do. Nesting it under a directory yog rebuilds
would make a reseed a revocation. Entries sit *inside* `wire/`
(`wire/workspaces/`, §8.2) for the same reason: an entry is the same
operator-provisioned, irreplaceable class of fact.

**An address is one fact with one home, and the home is the relationship**
*(amended bl-aaec)*. A server binds its own `wire/address` and a local seat
dials it; a workspace held elsewhere names its host in its own entry's
`address` file (§8.2). Every address still has exactly one file and no flag —
and no server-name knob either, because the name a client verifies is read
off the address it dialled (an IP literal is an IP identity, anything else a
DNS one).

**Paths never cross the wire.** *(Landed, bl-f5f6.)* Boundary types addressed
workspaces and projects by absolute `PathBuf`; across machines those are
meaningless and a disclosure besides. The wire spelling is now the **name**, on
the types themselves — `Action`, `Query`, the nested payloads they carry
(`monitor::Verb`, `fleet::Verb`, `fan::Obligation`, `config::ConfigFile`,
`start::Payload`, `start::Prepared`), the line's `Context`, and the two `Reply`
fields that identify rather than locate. The server resolves a name to a path at
the dispatch chokepoint. The rulings below belong here rather than in a ball
body, and they have accumulated rather than arrived at once: bl-f5f6's four, the
live-enumeration barrier bl-6c9e added, and the conversation noun bl-49bc added
— so they are listed rather than counted.

- **The name of a workspace is its directory leaf; the name of a project is
  derived.** The rule differs because the nouns do (`src/naming`). §3.1 already
  says a workspace's leaf *is* its name and §3.2 already makes that same leaf
  the `--as` identity every ball claim is stamped with — so there is nothing to
  invent, and **a foreign workspace needs no special case**: litany's
  `workspaces/`/`replays/` leaves are the auto-ids the tab strip already paints
  as their identity. Two roots holding one leaf is a world whose §3.2 join is
  already ambiguous — both would claim `--as home` — so the resolver refuses
  naming the token instead of inventing a disambiguator for a world that is
  broken one level down. A **project**, by contrast, has no name at all: its
  identity is the decoded balls invocation path (§5.1 #1) and two checkouts of
  one repo legitimately share a basename, so its name is the shortest trailing
  run of components no other enumerated project shares — the basename wherever
  that is already unique. The §11 roster label is that same name, elided, so
  what the operator reads off the left panel is the word they may type at
  `--project`.
- **The third noun is the CONVERSATION, and the rule differs again** *(bl-49bc)*.
  A workspace and a project are resolved over an enumerated set of *paths*; a
  conversation's identity is a **pair** — litany's id (its branch name, and the
  only half that addresses a path) beside the §3.3 name it wears — so it is
  addressed by **an agent id, or the unique stored name a living agent wears**.
  That is not a vocabulary yog invented: it is litany's own
  (`workspace::agent_name::resolve`, "an exact id match first, else the unique
  living agent wearing that name"), and the two spaces are disjoint by
  construction, every id opening with the compact `YYYYMMDDTHHMMSSZ` stamp and a
  name that reads like one being refused at creation — so the resolution never
  guesses which reading was meant. It had to become a contract because a
  `/prompt` receipt answers with the **minted name** (the root has no id until
  its detached driver writes `agents/<id>`) while the terminal's usage said
  `--agent ID`: the handle composed with `message`, litany's one name-resolving
  verb, and with nothing else — empty inspector reads, refusals from `stop` and
  `retarget`, and, worse, *successes* from `floor`, `flag` and `seen`, which
  write yog's own id-keyed rows and so left policy that governed nothing. One
  vocabulary rather than a translation table: the receipt keeps publishing the
  name and every agent-addressed `Action` and `Query` accepts it. `Action::agent`
  / `Query::agent` (`src/boundary/address/agent.rs`) are the tables; the ladder is
  id-shape → the published derivation (the same set every read answers from) →
  disk, that last rung being the bullet below's barrier one noun down. Unknown
  and ambiguous refuse, and so does the ladder's legacy display-only rung, which
  is a title no ref answers to and never was an address. **The disk rung holds
  before it refuses** *(bl-802a)*: the driver commits `agents/<id>` a second or
  two after the fire has answered, so a refusal inside that gap is a race and
  not an answer — `start` then `follow` failed every time it was typed. A name
  that resolves pays one look; only a name with no answer waits, three seconds,
  and then refuses as before. See DESIGN §8.5 for why the wait is here rather
  than inside the fire.
- **The resolution is one function, at the chokepoint, ahead of the table.**
  `Action::workspace()` / `Action::project()` / `Query::workspace()`
  (`src/boundary/address.rs`) are tables *on* the enums; `dispatch` and `answer`
  each resolve once, before their match, so no arm re-derives an address and an
  unresolvable name refuses — naming the token, the codec's own strict-decode
  discipline — before anything runs. A gesture that names no workspace resolves
  to nothing and no arm reads it: the general path with no input, not a case of
  its own. The mapping is read backwards at exactly one place too — the frame
  spells `Snapshot::ws_name` / `project_name` where a seat's *selection* becomes
  a gesture (`AppModel::line_context`, the click-glue), over the same enumerated
  sets the resolvers read. Two directions, one mapping.
- **The set it resolves over is the live enumeration, so a birth is a barrier**
  *(bl-6c9e)*. The intake builds each gesture's environment with the §3.1
  enumeration as disk holds it — three readdirs, folded over the published
  derivation's cached copy by `app::addressable` — and only then narrows it by
  scope. Resolving over the *cached* set meant an act that founds a workspace
  answered before the worker had enumerated it, so the very next call refused the
  name that reply had just made addressable: `/prepare` then `/prompt` could not
  compose two processes deep, and the window's own posted receipt earned `unknown
  workspace` for the workspace its previous act had founded. **When an action returns a
  newly addressable resource, its success reply is a barrier for every boundary
  call after it** — kept as a *query*, not a claim: nothing stored, nothing
  republished, no wait. Three consequences, all of them wanted. Scope is
  untouched, because it still narrows by **registration** and the create's
  auto-registration writes that in the same breath — the live set makes a workspace
  *enumerable*, never *authorized*, and a certificate nobody seated still gets
  `unknown workspace "x"` for a workspace it can prove exists. The steady state
  allocates nothing (the two sets agree; the published `Arc` is handed straight
  back). And the rule runs backwards for free: a workspace §3.6 deleted stops
  resolving at once rather than at the next sweep.
- **Both nouns, and the refusal names what it could not match** *(bl-3377)*. The
  bullet above folded workspaces and left the **project** noun on the cached
  copy, so a `yog bl prime` inside the world was refused by every ball gesture
  for a whole sweep — `unknown project "proj"`, byte-identical to a typo, and
  the same line one sweep later succeeded. A project enumerates the same way
  (§5.1 #1, one readdir of the balls clones dir) and now folds beside the
  workspace set, inheriting every consequence above. And because `--project`
  takes a *derived* name that **no gesture answered** — `/balls` and `/board`
  carry a project only for balls that exist, so a primed project with no balls
  is a word the operator cannot learn — the refusal carries the set it could not
  match, bounded and then counted. That is a listing verb dissolved rather than
  added: the refusal is where the question is already being asked, and `naming`
  is already the one home of both names. Scope runs first, so a scoped client is
  told what *it* may address and never that something else exists.
- **A reply speaks the name where it IDENTIFIES and the path where the path
  IS the answer.** `WsRow` identified a workspace by carrying the whole
  `Workspace` — path, kind and, for a named one, a `name` beside the path. It
  now carries the name and the kind: §3.1 makes the leaf the name, so the field
  that was already the identity became the whole of it and the path went. A
  field whose *subject* is a filesystem location, by contrast, keeps path
  semantics, because answering it by name would answer a different question.
  bl-f5f6 listed four such fields as a residual to be narrowed once a transport
  made the distance real. **§8.1 is what became of that list.**
- **`Prepared::name` is gone, not migrated.** It carried the §3.2
  `--as`/`YOG_NAME` stamp beside a `workspace` path. Once `workspace` became the
  name, §3.1 and §3.2 made the two fields one string twice — so the second went
  rather than being kept in step.

### 8.1 The path-typed reply residuals, closed (bl-ccf7, bl-b4b5)

The list was four items and it was wrong about one of them; three narrowed, and
the fourth is now a ruling rather than a residual. **The question each answers
is "what does this field's subject actually make computable?"** — not "can a
path be shortened", which is why three of the four ended up carrying *less*
rather than carrying a relative spelling.

- **`Reply::Applied { file }` carries nothing at all.** It said the absolute
  path that now held the staged text. But a `ConfigFile` **determines its own
  location** — the named workspace's own `config.toml`, `models.yaml`,
  `workflows/<name>.yaml`, `cadence.yaml` — so the field was the destination
  the gesture had just named, respelled as the server's home root. One
  computable fact said twice, and the second saying was the disclosure. The
  receipt is now `Reply::Applied`, the `Nudged`/`Acked`/`TrailCleared` shape:
  *it landed* is the whole of what a write adds to the address it was given.
- **`Reply::Marks { space }` is gone for the same reason, one level deeper.**
  It was answered on the argument that "which branch" and "whose branch" are
  one question. That argument expired at the §16.3 per-agent ruling: a
  workspace's marks space is now *always* its own (`marks` in the workspace's directory), so the read
  is a pure function of the workspace the gesture named and the field could
  never have answered anything else. `Reply::Marks { branch }` — the branch,
  re-read after the write, exactly as before.
- **`WorkDiff`'s `Attempt::project` is the project's §5.1 #1 wire name.** This
  one identifies rather than locates, so it took the *name* this section's
  first bullet already rules for a project: the shortest unique trailing run,
  the word the §11 roster labels it with and the word `--project` takes. The
  patch read that needs a real repository (`workdiff::patch`) now takes the
  snapshot and resolves the name at that one seam — the same round trip
  `Snapshot::project_name` / `project_path` already owns, read in both
  directions rather than a path carried so one caller need not ask. Its one
  visible cost is the Work tab's copy-paste hint, which was `git -C <abs> diff
  …` and is now the range beside the project's name: a `-C` a remote seat could
  not have run anyway.
- **`Files` was never a residual, and the list was wrong to name it.**
  `FilesView` is `FileEntry { rel_path, … }`, `/`-joined from the worktree root
  since it was written, and `Preview` carries no path at all. The absolute
  worktree root exists only server-side. Nothing was narrowed here because
  nothing crossed.
- **The join row's own two paths were the residual this list missed, and they
  are closed** (bl-b4b5). `JoinRow::project` and `JoinRow::workspace` rode
  `Reply::Balls` — and, copied off it, `BoardRow`'s two — as absolute paths
  under the server's home, which is neither usable nor unseeable on a thin
  client. They are the §5.1 #1 project name and the §3.1 workspace leaf now, the
  same two words the `bl` family's actions already take, so a seat holding a
  focus can select its own workspace's rows without joining the answer back
  against the server's table (bl-7407's refused shape). The server resolves
  either back at the one seam that owns the round trip
  (`Snapshot::project_path` / `ws_path`).
- **`Prepared::binding` stays a path, and that is now the ruling.** It is
  litany's `--cwd`: minted by the server at `Prepare`, relayed back verbatim
  inside `Action::Prompt` by a seat that never reads it, and read again by the
  server to seed the working-directory mark and to discover the §3.7
  instruction pins. Both narrowings §8 imagined are worse than the disclosure.
  An **opaque handle** needs a mint→resolve table, which is durable state for a
  fact that is already computed — the one thing the file religion and the
  single-source rule both refuse — and it would be state whose lifetime is a
  composer draft's. **Re-deriving it at the fire** means a second derivation of
  the work target beside the executor's cross-checked worktree, and §3.3's
  whole point is that there is one. So the binding crosses as a path, and what
  it discloses is bounded and stated: a server-side directory name, to a seat
  that was already told the workspace it belongs to.

  It is one a **remote seat cannot use and does not read** — which makes it a
  disclosure and not an interop defect. Closing it wants the thing §9.5's
  residual wants: a ruling about what the local window *is*, because the shape
  that dissolves it (`Prepared` becoming opaque to the seat entirely) is only
  affordable once one seat's read path is the only read path.

  **This bullet claimed to be the last one and was wrong** (bl-22ab). It read
  "since bl-b4b5 this is the only path-typed field left on the reply surface",
  which was a statement about the *list above* rather than about the surface,
  and the surface was never swept for it. Four fields were still spelling
  server-local paths, and the one that mattered is now closed:

  - **`QueueRow::workspace` was a `PathBuf` and `/attention` answered it**, so
    the §6 decision queue — the one read whose whole product is *an address you
    answer* — handed back a pair that `/seen`, `/message` and `/stop` all refuse
    with `unknown workspace`. It is the §3.1 name now, the token the gestures
    take, and `app::tests::attention` posts the answered pair straight back as
    a `/seen` to prove the round trip rather than the spelling.
  - ~~**Three remain**~~ — **two remain, and `search::Address` is closed**
    (bl-764a). Its three fields were not mere disclosure: the ball arrived as
    *"no conversation search: a client can only scroll"*, and the survey found
    the query was never missing — `Query::Search` already spans conversation
    names, goals and transcript text and answers one hit per selectable
    address — but its answer was unusable off-box, because a conversation
    hit's `workspace` key carried the server's absolute path where every
    gesture and every read (`/transcript`, `/agent`) takes the §3.1 name.
    Exactly the QueueRow defect above, on the read whose whole product is *an
    address you ask next*. So the ruling is the JoinRow one, not a new query
    family and not a parameter: **a hit is an address, and every address
    field crosses as the wire name** — the §3.1 workspace leaf on
    `Workspace`/`Conversation`, the §5.1 #1 project name on `Ball`, resolved
    back through `Snapshot::ws_path` / `project_path` at the one seam that
    owns the round trip. `Found::unreadable`'s prose names its sources the
    same way (`<workspace>/<agent>: …`), because the gap rides the same reply.
    No protocol bump, on the bl-22ab reading: the field always *meant* the
    address, and the path was the regression. A seat wanting a
    title-only filter over the roster it already holds still filters
    client-side — the answer to "search conversations" a seat can give alone —
    and asks the server only when content must be read, which is what the
    server-side corpus (goal + transcript bytes, re-read at ask time) exists
    for.
  - ~~**Two remain**~~ — **none remain, and the sweep is on the record**
    (bl-ef16). This bullet said the last two were *"disclosure rather than
    broken addressing"*, needing a ruling and not a rename. That was half
    right, and the wrong half was the one that mattered.

    `fleet::Facts`'s `workspace` and `project` were **broken addressing**, the
    bl-22ab shape exactly: they ride `Reply::Board`'s `fleet` list under the
    keys `workspace` and `project` — the two words every gesture and every
    `--project` take — with server-absolute paths as their values, one array
    away from a `BoardRow` spelling the same two facts as names. So the rename
    was the ruling: the §3.1 leaf and the §5.1 #1 wire name, folded where
    `facts::of` already had both. The server kept needing the directory (the
    §4.3 pilot spawns into it), and it resolves at **one** seam, as
    `WorkDiff`'s project does: `Snapshot::armed_path` — over the
    `cadence.yaml` arming table's own keys, not over the §3.1 enumeration,
    because an entry arms a directory verbatim and a loop may be armed on a
    workspace the enumeration has not reached; answering that loop "unknown
    workspace" would stop it planning, which is a behaviour change and not an
    addressing fix. No protocol bump, on the bl-22ab reading again: the fields
    always *meant* the address.

    `OpRow::cwd` **stays a path, and that is the ruling.** Its subject is
    where a command ran, which is the case §8 already exempts — a name answers
    a different question, and the trail's whole purpose is that the row is
    what happened. `OpRow::argv` is the same fact one field over (an argv
    rewritten into names is not the argv that ran), and so is the drift
    finding `app::drift` writes into a row's `stderr`, whose subject is the
    root a derivation failed over.

  - **The rest of the sweep, since bl-22ab asked for one and no ball had
    recorded it** (bl-ef16). Every remaining wire-reply field that serializes a
    path, with the §8.1 question asked of each — *does this IDENTIFY something
    the asker can name, or is the path itself the answer?*

    **Locate — the path is the answer, all keep:** `Prepared::binding` (ruled
    above); `Reply::Files`' `working_dir`, the §3.3 cwd mark whose entire job
    is saying that the work went somewhere this listing does not reach and
    where; `OpRow::cwd`/`argv`/drift `stderr`, above; the offer's refusals
    in `dispatch::offer`, which name a file on the server box because the
    remaining act is the operator's own (`run … where the CA lives`), and an
    offer is operator-grade. (`Held::reason`, the control's sentence about a
    parked call, was a fifth until bl-42c7 removed the hold.)

    **Not residuals at all:** `FileEntry::path` and `WorkDiff`'s per-file
    `path` are repo-relative and always were; `Lineage::files` and
    `GoverningConfig::files` are tree paths inside a config commit;
    `Payload::Path { dir }` travels on a *gesture*, where the operator typed
    the directory; `Workspaces::stale` and `growth` render an age and a
    conversation's §3.3 name, no path in either.

    **Identify — leaks, and closed here:** `fleet::Facts`' two, above, and the
    two **refusal strings**, which are reply bodies (`{"ok": false, "error":
    …}`) and had never been swept because the list only ever asked about
    fields: `control::answer_hold`'s *"nothing is held on X in \<ws path\>"*
    (gone with the gesture, bl-42c7) and
    `answer::queue::mark_seen`'s *"no conversation X in \<ws path\>"*. Both now
    say the §3.1 name — which is the token the seat addressed the gesture by,
    so the refusal names what the asker named.

  The general lesson is the one bl-f5f6 already paid for once: a type migration
  is finished when the **encoders** are swept, not when the types the ball named
  are. A field whose key matches a gesture's and whose value does not is worse
  than one that plainly does not match, because it reads as an address.

### 8.2 The client-side workspace (bl-aaec)

**The ruling** (operator ruling 2026-08-24): a client can be a client of many
servers, and the client-side workspace is what names one — its own mTLS
material, its own address, its own conversations, separate everything. This
section is that ruling made structural; §1.5, §1.8, §2, §6 and §7 carry its
other amendments.

**An entry is a directory, and its shape already existed.**

```text
<yog-data-root>/wire/workspaces/<leaf>/
    ca.pem        the HOST server's anchors — that operator's trust root
    client.pem    this box's leaf for this workspace (one certificate = one
    client.key    client identity, §2 — so separation is §2's own rule)
    address       the host server, host:port — "the server", entire
    workspace     OPTIONAL: the name this workspace bears on its host, when
                  it differs from <leaf>; absent, the leaf is the name
```

Four of the five files are exactly the material a pure-client box already
holds flat (`material::read_dir` with `Role::Client` reads an entry
unchanged): an entry is that directory, one level down, named. `<leaf>` is
the *client's* name for the workspace — the name the window's roster and
every gesture resolve — and `workspace` exists because a host's namespace is
the host's fact (§9.6: global per server) and two hosts may both call
something `home`: the remedy for a collision is a local rename, which is
`mv`, never a server-side rewrite. The mapping between the two names is spent
at exactly one place, the channel boundary, in both directions — a gesture
crossing the wire carries the host's name, a reply landing is labelled with
the leaf — the same two-directions-one-mapping discipline as §8's
`Snapshot::ws_name`.

**Separation is not a mechanism; it is the absence of one.** Entries share
nothing: not anchors (two servers are two operators' trust roots), not leaves
(one certificate = one client identity, and the provisioned norm is one leaf
registered in exactly its one workspace — then §1.5's invisibility is the
wire's own fact rather than a rendering choice), not addresses, not
conversations. An operator who registers one leaf in several workspaces on
one host collapses that channel-level separation to presentation — lawful,
and theirs.

**The window's channel set.** The window is a client of the server in its own
process — over loopback, on the window leaf, at the address only that
listener knows (§8) — plus one channel per entry, each on the entry's own
material. The roster is the union: a workspace is a workspace, and which
server hosts it is a fact painted on it, never a mode the window is in. Names
resolve over the union — local leaves and entry leaves in one namespace — and
a collision refuses naming the token, §8's two-roots-one-leaf rule with the
same remedy shape (rename the entry). Per channel, everything §3 ruled holds
unchanged: the asker's pass at human cadence, the poster's exactly-once act
routed by the workspace it names, the follow lane dialled at whichever
channel hosts the focused conversation, the searcher fanned out and unioned.
A channel that cannot be dialled is *that channel's* workspaces painted
unreachable — the bl-dc14 refusal discipline applied per entry, never the
whole shell, which stays reserved for the one wire the window cannot exist
without: its own.

**The reframe, tested and taken in half.** The proposal was that "local" stop
being a special case — the loopback server one entry among N, the window
picking one. Half holds: loopback stops being the *only* channel, and
`Server::window_seat`'s forced `loopback()` stops defining the window's shape
— it becomes one channel's address resolution among N. Half is rejected, for
cause. The loopback channel cannot BE an entry, because an entry's address is
a file and the loopback address is a `:0` answered in RAM by the listener
that bound it (§8, bl-dc14) — writing what it became to disk each boot would
store a runtime fact, the drift the one-home rule exists to refuse. And the
window does not "pick one": the ruling is a client of MANY servers at once,
so the window attaches to every channel it holds; picking would make the
window modal, and the mode would be the new special case.

**What a seat verb does with entries.** `yog seat` and `yog tool-host`
resolve the gesture's workspace name over the entries first; a name no entry
holds — and a gesture naming no workspace — goes where it always went, the
flat directory's client material. The flat directory therefore remains what
it has always been, the box's own root: its server's material, its window
leaf, and the one client relationship the box holds without naming it.
Everything beyond the box's own server is an entry.

**As landed (bl-4e31).** `yog seat` resolves the typed gesture's workspace
name over the entries first (`wire::seat::channel`), dials that entry's
channel on that entry's material, and re-encodes the gesture carrying the
host's name **only** where the entry renames it — the one write site the
mapping is spent at, with the operator's own envelope crossing byte for byte
everywhere else. An entry that exists is the answer to its name even when it
cannot be dialled: a half-provisioned entry refuses with its own sentence
rather than falling through to the flat root, which would send a gesture to
the wrong server on the strength of a missing file.

`yog tool-host` has **no name to resolve**, and that is not a gap: none of its
three gestures addresses a workspace — an advertisement and the routing leg's
two address a *machine* (§5) — so what an entry adds it is a second server to
be present at, never a name to rewrite. It therefore serves the flat channel
*and* one channel per entry, each on that entry's own material and so under
that entry's own client identity (§2's one-certificate-one-client, which is
what makes the advertisements separate without a mechanism). One thread per
channel and execution serial *within* each, so §10's deferred-concurrency row
is per-host and untouched. A channel it cannot open is said once while its
neighbours are served; only a box holding **no** channel at all refuses
outright — and a box whose flat root is merely self-provisioned (`:0`, §8)
loses that one channel and keeps its entries, which is what a pure-client box
holding a local server looks like. With zero entries the whole of that is one
channel and one sentence: exactly what a tool host was.

**As landed, the window's half (bl-028a).** The model holds one standing-question
set per channel (`wire::channel`) and the set of them (`wire::channels`), which
the server composes at boot because the server is what holds the world. The
roster the frame paints is the union across those slices, local first and then
the entries in leaf order, every row carrying the channel it came from — a
client-side stamp, so no origin crosses the wire and no reply type grew a field
the server cannot fill. Names resolve exactly as `wire::seat::channel` resolves
them: an entry is the answer to its leaf, and every other name — and every
question naming no workspace — goes to this window's own server. **A collision
is read off the union and refuses in place of the answer**, which is the sentence
every read surface already paints, and it names the token and the remedy:
*"ambiguous workspace "home": this window's own server and the entry "home" hold
that name and the union is one namespace — rename the entry (`mv` its directory
under `workspaces/`), never the workspace on its host."* An entry's leaf is
unique on disk, so the only token two channels can both hold is one an entry
claims and another channel already names; that question costs a look at the
composed roster and is asked only when an entry claims the name, which is why
**zero entries is byte for byte today** — nothing claims, nothing is resolved,
nothing extra is asked.

**An entry wears a row before it answers.** The entry IS a workspace this box
participates in, so it appears in the roster from the moment the operator
provisions it, carrying the zeros it honestly has — the §3.4 raise claim's shape
one noun over. What fills those zeros is the entry's own asker, below.

**As landed, the four threads (bl-670c).** The window attaches to every channel
it holds, and the four halves of that attachment differ by what each does with
the set rather than by any second mechanism.

- **One asker per channel** — its own thread, its own seat on that entry's own
  material, its own slice. That is where the isolation is: a seat's dial is
  bounded by the kernel's connect, so a host off the network parks one thread
  while every other channel keeps being answered on its own. This section's
  *"the window's cost is linear — one channel, one asker pass per cadence
  period, per entry"* is that cost, paid deliberately. **Only the loopback
  channel seats the window** (§4.1): a registration is a file on the host's
  disk, written by the operator who owns that box, and nothing on this side of
  the wire may write one.
- **The poster routes**, sending each act down the channel the workspace it
  names resolves to — which is what makes §7's amended fact-locality true for
  ACTS: a foreign workspace's seen and pin gestures land at its host. Exactly
  once is untouched and structural, routing picking a channel rather than
  duplicating one. It stays a single thread: acts were serialized among
  themselves from the day that thread existed, because *"an act runs as long as
  the verb behind it"*, so a dead entry's act is a slow act rather than a new
  class — and the reads that must never wait behind one have a thread each.
- **The lane resolves**, because one conversation is focused: it is dialled at
  whichever channel hosts that conversation's workspace, and a subject crossing
  the boundary is the re-ask the lane already performs whenever a subject moves.
- **The searcher fans out** and publishes the union *as it arrives*, local
  channel first and then the entries in leaf order. Each host's block stays
  ranked and bounded by that host — no global ordering, dedupe or clock is
  promised across servers — and the union is not re-cut to `MAX`, which would
  silently delete a whole host's answer to keep a bound already kept once per
  server. An entry's refusal is named with the entry that gave it; the local
  channel's is not, an unattributed sentence having always meant this window's
  own server.

**The union's collision is a fact about the ROSTER, and only the roster asks
it.** A read of a colliding name refuses with the sentence above. An act, a
follow and a search hold no roster and need none: *"an entry that exists is the
answer to its name even when it cannot be dialled"* answers them outright, which
is the rule `yog seat` has resolved by since bl-4e31. Two readings, one remedy —
rename the entry.

**A remote name still has no local PATH, on purpose.** `Snapshot::ws_path`
resolves the *painted enumeration*, whose members are directories on this box;
a workspace hosted elsewhere has none, so `focused_workspace` answers `None` for
one. Every surface whose content is a name-addressed wire read works over the
union unchanged — the roster, conversations, the transcript, marks — and every
surface that still wants a path is one whose subject is a file on **this** box:
config editing, the ball store, a spawn's working directory. Withholding those
is correct rather than pending. The one residual is the frame's implicit ack
(`ui.json`, keyed by path), which records nothing for a remote conversation
while the explicit `MarkSeen` act routes to its host like any other.

**Withholding it is the whole rule, and flattening it was destructive**
*(bl-e349)*. `None` here means *this box has no directory for that workspace*,
and it is one answer away from `None` meaning *nothing is focused at all* — so a
surface that reads the focused **path** where it wants the focused **name** reads
the two as one state. The §8.1 start did: it took `focused_workspace()`, fell
through to §3.1's bootstrap default, and fired the operator's goal at a LOCAL
workspace called `home` — founding it, focusing it, and running an agent in it,
with the tab flip as the only thing the operator saw. One rung down, the pane's
own fire flattened the same `Err` with `unwrap_or_default()` and posted the act
at `PathBuf::new()`. **No arm may resolve a start to a path it invented.** The
three answers are one rule (`AppModel::start_path`): an enumerated name is its
own path, a name no channel holds is the place a `Prepare` would found it (the
§3.1 names root — the chokepoint's `resolve_workspace` read from the frame's
side), and a name an entry holds has **none**. The frame-side folds a start
holds — the §3.4 raise claim, the start claim, the pending echo — are every one
of them keyed by path, and every one of them is local optimism standing in for a
read that arrives on the entry's own slice: they skip, and the act itself is
untouched, because an act is addressed by the NAME the poster routes it by.

That is also what makes the §8.1 pair routed end to end. The `Prepare` names the
workspace and goes down its entry's channel, where §4.1's raise founds it **on
the host** and auto-registers its creator (§1.4's material clause, unchanged);
the `Prepared` that comes back is renamed to the leaf at the channel boundary
like a roster row, because the name it carries is handed straight out again as
the next act's address — an unrenamed one would route its own `Prompt` back to
this window's own server, which is the local misfire the mapping exists to
prevent.

**How material reaches an entry** — §1.4 verbatim, forever. On the host, the
operator mints a leaf for the visiting box (`yog wire-certs` issues an extra
client leaf under a stated common name — the one recipe, one more artifact it
can be asked for) and writes the registration (§4.1's `mkdir` and `touch`).
The anchors, leaf and key are carried to the client box by hand — the same
out-of-channel act the certificates always rode — and written into
`wire/workspaces/<workspace>/` beside an `address` the operator states. **That
directory's name is the workspace's, never the common name the leaf was issued
under** (bl-686c): a client routes a gesture by the workspace it names, so
material filed under the leaf's name is a channel no gesture can address —
present, valid and unreachable. The two names are free to differ precisely
because the identity is the name *inside* the certificate (§2), which is why
the mint's instruction spells the destination from
`material::ENTRY` and not by hand. A hand-carried entry has no first-connect
ceremony; an offered one has exactly §15.1's. A workspace that does not
yet exist on the host is founded by the entry's own first `Prepare` (§4.1's
raise), which auto-registers its creator — in-channel work, on material that
moved out of channel.

**Migration: none.** A box with a flat `wire/` and no `workspaces/`
directory is the general path with zero entries and behaves as before, byte
for byte — the self-provisioned loopback root keeps its meaning, the window
keeps its one channel, `yog seat` keeps its flat read. The one deployed shape
that *should* move is a box whose flat directory was a copied client set
aimed at another machine: one `mkdir` and one `mv` turns it into the entry it
always was. Nothing forces the move; the flat spelling stays lawful as the
box's own root.

**What this does not solve, on purpose.**

- **Offline.** A client holds material and RAM (§6); a workspace whose host
  is unreachable paints unreachable and holds no cache to read. §11's
  rejection of syncing the world at clients is load-bearing here: offline
  reading IS a synced world.
- **Cross-server aggregation.** Search fans out and unions; attention ranks
  across channels over each host's own facts. No global ordering, dedupe or
  clock is promised across servers — each host's timestamps are its own.
- **Revocation propagation.** Deleting an entry un-participates this box; it
  revokes nothing. Revocation stays the host operator's act (§4), and the two
  ends can disagree: a revoked entry is a dead channel painted unreachable, a
  deleted entry with a live registration is a host waiting for a client that
  never dials. Both are legible; neither is reconciled.
- **A lying host.** A client trusts each of its servers about that server's
  workspaces, so a compromised host can paint lies onto its own tabs. What
  separation buys is the boundary: it can say nothing about another entry's
  workspaces, and it ever held only what its channel's replies carried —
  which, for a client of RAM, is nothing durable.
- **Moving a workspace between hosts.** No federation, no export: a
  workspace's world lives on its host (§1.1) and this design gives it no
  second home.
- **Scale in entries.** The window's cost is linear — one channel, one asker
  pass per cadence period, per entry. Entries are operator-provisioned by
  hand, so N is small by construction; nothing here is sized for a box
  holding hundreds, and no mechanism was added against a problem that
  provisioning friction already bounds.

### 8.3 Sign-in follows the workspace (bl-61bf)

**The gap, found live.** A seat registered into a workspace held elsewhere
(§8.2) could fire chats there and could not sign it in: the Login flow (DESIGN
§8.3) spawned `bz --login` on the seat's own box with a locally derived workspace directory,
so the credential landed in the seat's own directory while the host's — the one the
workspace's agents read (DESIGN §16.2) — stayed empty. Structural, not a
misclick: the loopback AuthCode flow binds its redirect beside the browser by
construction, and the spawn was the window's, so no spelling existed that put
the browser at the seat and the credential in the host's workspace directory.

**The ruling: the sign-in is an act on the boundary, executed by the SERVER
inside the named workspace's directory, streamed to the invoking seat.**
*(Generalised by §5.7, bl-0369, landed bl-7467: executed by the brazen the row
names — the server's for a bare row, a registered machine's for
`<row>@<client>` — and the rest of this section reads unchanged with "the
server's box" taken as "the box that holds the credential". The run, its
lane and its outcome row are the same child either way; §5.7's* The listings
and the sign-in, as landed *says what the child is.)* bz runs
where the workspace is, so the credential lands where the agents that need it run,
and the custody stance survives unchanged at both ends: DESIGN §5.1 #22 holds
— yog pipes the flow's lines and never a credential — and **nothing
credential-shaped ever crosses yog's wire**; the token moves from the provider
to the server's own box over the provider's channel, exactly as a local
sign-in always did. What crosses the wire is bz's human-facing stream — the
authorize URL, a device code, a failure's reason and remedy — an N-frame
answer like any other (§3).

The alternative — sign in at the seat, deposit the credential to the host —
was weighed and is recorded in §11. §1.4 was deliberately NOT the argument:
that section governs the channel's own material, and a provider credential is
a different object; the deposit loses on custody (§5.1 #22, §6), not on
bootstrap doctrine.

**Two verbs, and the wire gains nothing (§3). Landed at bl-c285**, in all
three serializations and with no wire vocabulary of their own; the seat-side
consumption is the seat crate's bl-e3c5, the flow branch bl-7c9f.

- `Action::Login { workspace, provider }` (`login`, `/login <provider>`) —
  since bl-0127 with an optional `code`, *The pasted-code sign-in* below —
  starts the run server-side — inside the named workspace's directory, the same `wall::env`
  lens the config reads spend, laid on the spawn as `wall::pairs_of` (bl-7c9f:
  one lens, because the flow branch reads the row through it too) — and
  answers at once with the run's standing (the `Marks` re-read discipline):
  the intake is one thread for the whole world, so an act that waited out a
  browser-minutes flow would stop every deposit converging — the same reason
  `invoke` queues and answers a handle (§3).
- `Query::LoginTail { workspace, provider }` (`login-tail`, `/login-tail
  <provider>`) streams the run's lines: buffered from the start, then
  live to the outcome, the settled exit the last frame. Re-ask replays — a
  dropped lane, a re-attached seat and a settled run are one case (the
  `Query::Follow` discipline, §10), and it needs no rule of its own because a
  lane holds nothing when it opens, so its first frame is the whole buffer. A
  pair with no run opens on **one empty frame**, not on silence: *nobody has
  signed in here* is a reading, and §10's honesty rule applies to it.
- Both answer in ONE frame at every intake that cannot hold a connection
  (`answer`'s own arm), which is the same fold answered once rather than a
  degraded reading — the follow lane's own discipline, unchanged.
- The run is server RAM, one per workspace × provider. A second `Login`
  (naming no code) on a pair terminates and replaces whatever stood — the
  operator's own restart is the cancel, so no cancel verb exists — and the
  termination happens **before** the replacement is spawned, so a child is
  never left racing its successor. *(The reason was once the redirect port an
  abandoned loopback flow held; the server fires no loopback flow since
  bl-0127 and the order stays for the plainer reason.)* A run older than an
  hour is swept
  (§5.3's mailbox bound), at the one moment the map can grow. One reader thread
  per run owns the cadence while the map owns the run, so two seats may hold
  lanes on one and a run **with no lane at all** still settles — settling is
  what appends the `ops.jsonl` outcome row server-side: it was always world
  state.

**One command line; the row's brazen picks the flow; every row is finished
from any seat** (bl-0127, operator ruling 2026-11-20: *a sign-in can be
managed by any seat — it is carrying the registration token over the channel,
the system working as intended*; brazen bl-2764 is the provider half). This
replaces the paragraph that stood here — *the flow follows the row's
capability; the browser follows the human* — whose second clause was the
defect: for a row with no device endpoint the server fired `--browser`, the
loopback flow, which opens a browser **on the box running brazen** and takes
its redirect **on that box's loopback**. On a box with a display and nobody at
it a browser opened for no one; on a box with none the run died at once with
the authorize URL never printed. Either way the lane showed a seat nothing it
could act on, and the remedy this section used to state — forward a port to
the server — is not something a phone can do or a foot's machine offers.

The server now fires **the bare `bz --login --provider <row>` for every row and
never `--browser`**, and reads no catalog first: which flow answers is the
row's own brazen's fact (DESIGN §8.3 rule 1 as amended), on the server's box
for a bare row and on the named machine for `<row>@<client>` (§5.7), with one
path through both. Two things can come back, and a seat can finish either:

- **A device-capable row** streams a verification URL and a user code and the
  child stays up polling the token endpoint. Unchanged since bl-7c9f: the
  human finishes in any browser anywhere and the run settles by itself.
- **A row with no device endpoint** answers brazen's *pasted-code sign-in*:
  the child prints the row's **authorize URL on stdout and exits 0 with
  nothing stored**, having parked the PKCE verifier and the CSRF state in its
  own credential store. That is not a sign-in and the run does not say it is:
  **a zero exit that wrote to stdout is a run waiting for a code.** The server
  states no `outcome`; it states `authorize`, the URL.

**The pasted-code sign-in, in the order it happens.**

1. A seat sends `login` for the row. The server starts the run and answers its
   standing; the seat opens `login-tail`.
2. The row's brazen — wherever it lives — prints the authorize URL and exits.
   The lane's frame carries the URL as a line, as everything bz says is
   carried, **and as the `authorize` key**, which is the fact a seat acts on:
   it never has to find a URL in prose.
3. The human opens that URL **in the seat's own browser** — a phone's, a
   laptop's, any — and signs in at the vendor. The vendor hands that browser
   an authorization code: on a page that displays it, where the row names the
   vendor's code-display redirect, or in the address the browser is sent to
   (a loopback address that does not load, because nothing listens there),
   where the row names only a loopback redirect. bz's own stderr line, on the
   lane, says which of the two this row will show.
4. The seat sends `login` again for the same row with **`code`**: what the
   human copied, verbatim — the code, the page's `code#state`, or the whole
   address. The server does not read it. It fires `bz --login --provider <row>
   --code=<pasted>` as the **same run's second command line**; the lines
   append to the lane the seat already holds and `authorize` leaves the
   standing.
5. That brazen checks the paste against the state it parked, exchanges the
   code with the verifier it parked, and stores the credential **on its own
   box**. Its exit is the run's `outcome`: 0 is signed in, anything else is
   brazen's reason on the lane and the §8.3 fallback beside it.

**What crosses, and what does not.** Outbound, the authorize URL: it carries
the PKCE *challenge* and the state, and it is meant to be opened by whoever
is signing in. Inbound, one authorization code. **Neither is a credential.**
The code is single-use and redeemable only together with the verifier, which
was minted on the box that holds the row, is stored 0600 beside its
credentials, and never appears on any stream; the token exchange and the
stored credential are that box's alone. So the custody ruling stands as
written — *yog pipes the flow and never a credential* (DESIGN §5.1 #22) — and
the sentence above it, *nothing credential-shaped ever crosses yog's wire*,
is now stated precisely rather than loosely: a code crosses, and it is not
credential-shaped, because holding it buys nothing. For that reason the code
is not hidden either: the command line that carried it is the `ops.jsonl` row
like any other, since a log line that could not be redeemed when it was
written cannot be redeemed later.

**The wire: two optional keys, edition 31, `PROTOCOL` unmoved (§3.2).**

| Where | Key | Type | Present | Absent means |
|---|---|---|---|---|
| request `login` | `code` | string | when the seat is handing back what the human copied | start the pair's sign-in (over) — the op's only meaning before the key existed |
| reply `login` (the act's receipt and every `login-tail` frame) | `authorize` | string, the URL to open | on every frame written while the run waits for a code | the run is not waiting for a code |

`lines`, `outcome` and `fallback` are unchanged. `lines` is still an append a
reader extends; **`authorize` is a standing fact a reader replaces**: the
newest frame's word is the truth, present or absent. It is never written
beside an `outcome`. A lane emits one frame when a run comes to wait even if
no line arrived with it, and a lane opened later replays it, because the run
stays until it is swept. No new op, no new reply kind, no new lane: the act
that starts a sign-in is the act that finishes it, and the read that follows
one follows the other.

Skew is harmless in both directions. A server older than edition 31 ignores
`code` and restarts the sign-in — but it never wrote `authorize`, so no seat
that honours the table above sends it one. A seat older than edition 31
ignores `authorize` and paints a lane that stops, without an outcome, on
bz's own instruction and URL: legible, and never a false *signed in*, which
is why the waiting run states no outcome rather than a zero.

**What can go wrong, and the one rule that answers each.**

- **A code pasted at the wrong seat, or by the wrong person.** There is no
  wrong seat: every seat on the workspace is operator-grade (§2) and the run
  belongs to the pair, not to who started it. And there is no useful wrong
  code: one issued for any other authorization fails the parked state or the
  vendor's own verifier check, and nothing is stored. The server keeps no
  notion of *whose* sign-in it is because nothing depends on it.
- **A code with nothing waiting for it** — never started, a device flow, a
  run already settled, a server that restarted and forgot its RAM. Refused at
  the act, naming `/login <row>`, with nothing spawned. One invariant: *a
  code is taken only by a run that stands with an `authorize`.*
- **An abandoned sign-in.** It holds nothing: no child, no port, no lease on
  a foot. The far verifier lapses on its own ten minutes after the URL was
  printed — a code offered later is refused in brazen's words, naming the
  restart — and the run is swept with every other at the hour. The credential
  the row already held is untouched throughout; starting a sign-in and
  walking away costs the row nothing.
- **Two seats starting the same sign-in.** One pair, one run: the second
  start replaces the first, the first seat's lane ends and its re-ask replays
  the newer run, so both seats are looking at the same URL. On the far side
  each start overwrites the one parked verifier, so **only the newest URL can
  be finished** and a code from the older one is refused. Nothing is merged
  and nothing is corrupted.
- **A lapsed or foreign verifier, a vendor that refuses the exchange.** All
  one case: the finishing command exits non-zero, its reason is the last line
  on the lane, and the fallback names the command that starts over.
- **A machine that does not answer.** The act no longer waits on it — there
  is no catalog to read — so the run starts and the `bz` arm's own two-minute
  patience says so on the lane (§5.7).

**What it leaves a foot free to do.** A device flow occupies its foot for as
long as its human takes (§5.7, *A sign-in occupies its foot*). A pasted-code
sign-in does not: each of its two command lines is answered in place and the
minutes in between belong to no process anywhere.

**Faces (one capability, N spellings — §3).** The window's Login pane aims at
the FOCUSED workspace across channels (§8.2): a local workspace asks this
window's own server, an entry workspace asks its entry's channel on its
entry's material, one pane either way. `yog seat` spells the same act and read
at a terminal. The run-by-hand fallback is per-channel: a local workspace
keeps `yog exec --ws … bz --login …`; an entry-hosted workspace spells the
`yog seat` act, because there is no `yog exec --ws` for a workspace this box does
not hold.

**What this does not solve, on purpose.**

- **A row whose vendor shows no code and registers no redirect a human can
  read back.** None is known; the limit would be that row's, and brazen's
  refusal is what the lane would say. *(This bullet used to be "a browser-only
  row signed in from a phone has no paved path". It has one now.)*
- **The loopback-redirect row's last step is a copy from an address bar.** A
  vendor that registers only a loopback redirect for the client (a desktop
  installed-app client, typically) sends the seat's browser to an address on
  the seat's own loopback, which does not load; the human copies it. That is
  the honest shape of that vendor's flow from a second device and not
  something the channel can improve — a seat MAY improve it for itself, by
  listening on that port while its own browser signs in and handing the
  address it receives to `code`, and nothing on the wire changes if it does.
- Re-auth when a token expires mid-conversation on the host: already owned —
  bz's silent refresh renews without interaction, and where refresh fails the
  auth-failed banner (DESIGN §8.3 rule 5) routes to this same one act, which
  any seat can now complete.
- A stored credential that refreshes afterwards is brazen's own (it owns what
  it minted); a row still borrowing a sibling tool's sign-in is not touched
  by any of this until somebody signs it in.

### 8.4 Enrollment, and the QR envelope — retired (§15.4; bl-7a14)

**Retired by §15.1** (operator rulings 2026-11-11), and the code is deleted
with it: the `enroll` act, its `enrolled` reply, and the envelope that reply
was carried in — a QR symbol, a pasted line, or files written by `--into`.
The envelope held the device's private key, so a copy of it was the device.

A device now joins by an **offer** (§15.1): an operator-grade seat mints a
one-time URL, the device claims it with a key it made itself, and the operator
approves the row whose confirmation word matches. No private key travels.
`enroll` sent to a server at edition 27 or later is refused in band as an
unknown op, and `corpus/shapes.json` records the three retirements (§3.2).

**What did not move with it.** The act also *adopted* a leaf `yog wire-certs
WIRE_LEAF=` had already minted, seating its registration. No gesture does
that now: `offer` refuses a name a leaf was issued under (§15.1), so a
hand-carried leaf is seated by hand, on the box that holds the CA —
`<state-root>/clients/<name>/workspaces/<workspace>` (§4.1). Every sentence
that used to name `/enroll` as the remedy names that file.

## 9. Build sequence

Each step is its own ball; boundary-surface work serializes (shared-surface
merges cost more than the work). Steps 1–4 are pure boundary-completion,
valuable with no network at all — they finish VISION V5 teleop parity.

1. **Boundary-complete the reads.** *(Landed, bl-6233.)* The
   transcript/inspector surface read disk on the frame thread and had no
   boundary spelling — the chats themselves were unreachable by any face but
   the window. Six Query/Reply pairs now cover it: `Transcript`, `Steps`,
   `Step`, `Files`, `Rail`, `Inbox`, each addressed by workspace + agent
   (name-based addressing is step 3, not this one), in all three
   serializations. Two rulings came out of it and belong here rather than in
   a ball body:
   - **The in-flight tail is folded, not dropped.** A live model call's tail
     is the snapshot's own `Stream`, which the `Deps` already carry, so
     folding it costs no read. Answering the committed half alone would have
     been cheaper and wrong — the window folds it, so a headless seat that
     did not would describe a different moment than the GUI does of the same
     instant, which is the divergence §3's "one dispatch surface, N
     serializations" exists to prevent.
   - **The pin is not answered.** A pin is a viewport fold, and DESIGN §8.5
     files folds under views, so `Rail` answers the notches and every
     inspector read answers unpinned — the same ruling `Conversations`
     already makes by answering the all-collapsed list.
2. **`Reply` decode**, with encode↔decode round-trip tests over the whole
   reply surface. *(Landed, bl-7067.)* Strict, on the gesture codec's own
   terms: an unknown `kind`, a missing field and an unknown token each refuse
   naming the offender, and the refusal `{"ok": false, "error": …}` reads back
   as the `Err` side. The discriminant is `kind`, **not** `ok` — a captured run
   spells its own exit verdict there, so a `bl close` that failed its gate is
   `ok: false` and is an answer, not a refusal. Three rulings came out of it:
   - **Round-trip failures were fixed in the ENCODING, never in the test.**
     Four facts left the window and never reached a headless seat: the search
     answer's own needle (bl-648a's whole point), the conversation row's depth,
     tone and standing alignment verdict, the display-only rung, and the §3.5
     figure's four token counters and its attribution class. Each is now on the
     wire. The reply file has no consumer that a widened object breaks — its
     readers parse JSON forgivingly — and the alternative was a codec that
     narrowed the answer silently.
   - **Derived text rides beside the fact, never instead of it.** `usd` beside
     `micro_usd` was already the tree's shape; the attribution clause and the
     fleet label now follow it, and the decode reads the fact and re-derives
     the text.
   - **Help resolves against the seat's own roster.** A `HelpRow` is four
     `&'static str`s out of a `const` table and no decoder can mint one — but
     help's subject is *the interface, not the world*, so the roster is an
     answer every seat already holds. An unknown verb refuses, naming it.
3. **Name-based addressing:** `PathBuf` leaves the boundary types.
   *(Landed, bl-f5f6 — the rulings are in §8.)*
4. **The shell paints only boundary payloads.** *(Landed, bl-1eb0 — see §9.4.)*
5. **The wire.** *(Landed, bl-b6fa — see §9.5.)* The mTLS listener, the seat
   transport, the framing, the certificate bootstrap, and `yog seat` — the
   wire's first shipped consumer. The deposit inbox remains for in-world
   callers (§3).
6. **Registration and scoping.** *(Landed, bl-8bbc — see §4.1, §7 and §9.6.)*
   The per-workspace registry, the one scope filter that makes an unregistered
   workspace absent, auto-registration on create, and the per-seat `ui.json`
   split.
7. **Tool hosts:** advertisement, rendering, routing, the litany seam —
   after its own design pass (§5). **Landed, in three parts.**
   - bl-4e08 (§5.1): the `advertise` gesture in all three serializations, the
     per-client `tools.json`, connection-scoped presence, and the
     `Query::Clients` roster the workspace surface renders.
   - bl-c907 (§5.2): the litany seam filled (`Fx::tool_injection`, litany
     0.0.9), the `clients` tool with its three ops, the durable per-agent
     loaded set, and the frozen definitions the prefix declares. The
     model-facing half is complete: an agent can see this workspace's machines,
     read what they advertise, and make named tools callable.

   - bl-024b (§5.3): the routing leg and the client-side executor — the four
     boundary verbs (`invocations`/`complete` for the tool host,
     `invoke`/`capture` for the asking side), the server-side mailbox beside
     the presence refcount, and `yog tool-host`, the client mode that reads the
     §5.2 config, advertises the projection of it, and runs what it is handed.
     An agent's call on a loaded remote name now crosses to the machine that
     advertised it and the capture comes back, verbatim.
   - bl-3455 (§5.2, later): the fourth op, `unload` — the symmetric
     subtraction the first pass deliberately left out. The set can now shrink,
     so a finished host stops riding every later assembly. It resolves against
     the durable document rather than the roster, which is why it is the one
     op that asks no server.

   The day the leg landed the same call succeeded with nothing above it
   changing, which is what the interim refusal was shaped to make true: an
   in-band non-zero result is what a vanished endpoint had to produce anyway
   (litany's §3.3), so the seam was complete and honest before the transport
   existed.
8. **The window becomes a client.** *(Landed. Opened bl-ae05 — see §9.7; the act
   path §9.8, designed and half-migrated in bl-4841 and **completed in
   bl-1747**, which deleted `AppModel::dispatch` and with it the window's last
   in-process gesture. Its read residual is §9.7's, and is scope rather than
   architecture.)* The operator ruling that settled §1.2 against §4.1, the
   boot's own mint, the window's leaf and its seating, the off-frame asker, and
   the first surface painted from a decoded reply. Its residual was the
   migration of the remaining reads and of the acts: **the acts are done**
   (§9.8 — every one of them crosses, and the second execution path §1.2 exists
   to refuse no longer exists), and the reads are bl-f297's list (§9.7).

   **Two rulings came out of it and belong here rather than in a ball body.**
   *Presence is not the routing predicate* (§5, amended): a tool host holds a
   connection only while it is waiting, so a busy one is absent and a presence
   test would refuse exactly the calls that would have succeeded — the queue is
   the predicate, and the caller's deadline is what makes a vanished machine
   visible. And *the asking side needs two verbs, not one* (§3): the server's
   intake is one thread for the world, so no gesture may wait on a tool.

### 9.4 Where orchestration stops and paint begins

The line, stated once because §9's step 4 is where it had to be drawn:
**`AppModel` may orchestrate; what crosses into paint is a payload the wire
could carry.** Orchestration is holding the focus, resolving it against the
published snapshot, memoizing a heavy build per derivation, handing a search
off and painting whatever landed — none of it crosses the boundary, and all of
it stays. What went is the frame deriving *out of* `GitTree`: names, marks,
liveness, descent and verb gates folded on the render thread from the server's
own agent set, which is a thing no client will ever hold.

It was mechanized as `rules/no-engine-tree-in-paint.yml` over `src/shell/**`
plus the three modules that rendered rather than derived. The rule went with
the paint layer it governed (bl-7942); what it enforced is now structural, a
seat being a separate program that links none of this. The test is **not which
module a type lives in** — it is whether
a `Reply` can say it: `AgentState`, `AgentMark`, `Flight` and `Tone` ride the
wire today and are lawful in paint; `GitTree`, `Agent` and `CommitNode` ride
nothing. Every other module under `src/` is server and folds the agent set
freely, because folding it is what the server does.

Four rulings came out of it.

- **The fat `Agent` gets a projection, not a diet.** `Query::Agent {workspace,
  agent}` → `Reply::Agent(AgentView)` is the family's seventh member, sharing
  the six inspector reads' address and envelope: the selection's id, its §2.3
  conversation root and the ancestor chain above it, the §3.3 name with its
  addressability rung, the tip the §5.1 #17 governing derivation takes, its own
  §3.5 liveness, the §6 marks it wears, the §5.1 #28 class in flight anywhere in the
  conversation, and the four §8.2 gates (present, nudgeable, stoppable,
  children). Every field is a fold the boundary already owned; nothing was
  derived here for the first time. That is the shape the rest of §9 wants:
  **what was missing was never the derivation, it was the spelling.**
- **A gate that is not derivable from a row goes ON the row.** `ConvRow` gained
  `stoppable` and `stop_children`. Neither follows from what it already
  carried: `state` is the badge aggregated over the whole subtree, so a quiet
  root with a working child paints Live and has no driver to kill, and the
  cascade's membership is the Stop menu's looser prefix test rather than the
  strict §5.1 #8 descent `direct` counts. Deriving them per row against a
  roster the seat had to be holding is what the ban forbids; deriving them once
  where the row is built costs one pass instead of one per row.
- **A name is resolved against a table, not a tree.** Painting a *third
  party's* name — a deposit's sender, in the two seats mail appears in — was
  `display_name_of` over `&[Agent]`. The ladder did not move (§3.3 still has
  one home); its input narrowed to `nav::convs::Titles`, id→title, which is
  buildable from the server's agent set **or** from a conversations reply's own
  `root_id`/`display` pairs. The second constructor is the claim made
  executable: a face holding replies and no world resolves the same names.
- **A residual is named rather than papered over.** The model picker's
  config-lineage tip crosses as `model_pick::ConfigTip` — two strings, plainly
  wire-carryable — but it is handed over by an `AppModel` accessor and has no
  `Query` of its own. The §11 picker family (lineage browse, `providers.yaml`
  reads at an oid, the write claims) is not wire-complete, and saying so is
  worth more than a query minted to close a checklist. It belongs with §9.5's
  transport, beside the path-typed reply fields §8 already lists as residual.

### 9.5 The wire, and what it does not yet carry

Landed (bl-b6fa): `src/wire/*` — the framing (§3), the two rustls
configurations, the server's synchronous accept loop, a seat's transport, the
material reader, and `yog seat`. `rustls` is a direct dependency by operator
ruling, and since bl-75ca its provider is `aws-lc-rs` rather than `ring`, for
the post-quantum key exchange §1 names; **no tokio** (the listener is `std::net` and blocking threads, so
AGENTS.md rule 8 stays vacuous) and **no rcgen** (§8's make target). Four
rulings are in §3 and §8 rather than in a ball body: the framing, the
listener riding the server, the material's home, and the address as one fact.

**What the wire adds to the boundary: nothing** — and that is structural, not
a promise. A connection's request goes to `ConsumerCtx::answer`, the same
function the gestures inbox calls, which decodes with the one codec and runs
the one `dispatch`/`answer`. The listener never sees an `Action` or a `Query`,
so there is no place a wire-only verb could be added.

**The residual, as it stood: the window was not a client.** §1.2 rules that
the UI operates entirely via RPC and that even the local case does the hard
split. What bl-b6fa landed was the channel, the server and a *terminal* seat;
the window still held the server it serves and read it in process. **bl-ae05
opened the read path** (§9.7) — the window now dials its own listener with its
own leaf — and what remains of this bullet is scope rather than architecture:

- A frame still paints the published snapshot (§7.2) for every surface but one.
  §9.4 finished the *taxonomy* — paint may name only what a `Reply` can say —
  and bl-ae05 built the delivery, but only the clients section (§5) is fed by
  it so far. The rest is a migration, surface by surface, with the transport
  already under it.
- ~~Per-seat UI state (§7) is undivided~~ — split by bl-8bbc (§7, §9.6).
- ~~The path-typed reply fields §8 lists as residual are still absolute
  paths~~ — closed by bl-ccf7 (§8.1): three carried a fact the address already
  made computable and now carry nothing, and the fourth is a ruling.
- ~~One connection per gesture~~ — kept, and ruled rather than deferred
  (§10, bl-ccf7). No follow-class `Query` yet; the framing carries a chunked
  stream already (§3), so the live tail needs a query, not a wire change.

Registration, scoping and reply filtering were deliberately **not** here: a
connection was trusted at certificate grade this step. §9.6 (bl-8bbc) closed
that, and the per-seat `ui.json` bullet above with it. **One residual in this
list is left, it is the read path, and §9.7 is why it is still here.**

### 9.6 Registration and scoping, and what the trust domain still is not

Landed (bl-8bbc): `src/registry/*` — the file-per-registration store, the
reserved `local` identity, and the certificate → common-name walk;
`Snapshot::scoped`, the one filter; `ConsumerCtx::answer_as`, the scoped
chokepoint; the raise in `dispatch`; and the two-document `UiState`. The
rulings live in §4.1 and §7 rather than in a ball body: the registry layout,
the identity spelling, the one-filter scoping, auto-registration without
create-detection, the raise-cannot-join rule and the existence-is-observable-at-
creation ruling, plus §7's key-by-key split and the `local` window's spelling.

**What the workspace-grade trust domain still is not.** §1.5 divides
workspaces and nothing else, and the landing divides exactly the
workspace-keyed facts. The **project** set, the balls projection, the §3.5 join
and the `ops.jsonl` trail are world-wide and every registered client sees all of
them. That is §11's standing rejection of per-tool and per-verb ACLs in force,
not an oversight — a finer policy layer is speculative until a second human
exists — but it is worth stating plainly, because "the workspace is the trust
domain" reads like more isolation than it buys: a client registered in one
workspace still reads the trail of every workspace.

**Narrowed for one class by bl-1dd3 (§4.2): a foot reads nothing.** The
sentence above is now about **operator-grade** clients, where it stands
unchanged and for its original reason. A foot-grade leaf may send three
gestures — advertise, wait, complete — and none of them reads a trail, a
board, a project or a transcript, so the residual does not exist for the class
most likely to be running on a box the operator trusts least. That is a
narrowing by *grade*, not the per-verb policy layer §11 rejects: two values, a
fixed set each, nothing to configure (§4.2 argues it in full).

**Two residuals, named rather than papered over.**

- ~~The window is not scoped, because the window is not a client yet~~ —
  **closed by bl-ae05** (§9.7). It carries `yog-window`'s leaf, it is scoped by
  its registrations like any client, and the server seats it in every workspace
  it enumerates (§4.1).
- **A workspace name is a global namespace.** Creation refuses on a collision,
  including with a workspace the creator cannot see, so two clients cannot both
  hold a workspace called `home`. Per-client name spaces would dissolve it and
  would also break §3.2's `--as` identity, which is the same leaf; the collision
  refusal is the cheaper answer and §4.1 records what it discloses.

### 9.7 The read path, and the ruling that opened it (bl-ccf7, bl-ae05, bl-adcb, bl-f297, bl-44e9, bl-13f9, bl-7407, bl-48ae, bl-296f, bl-b4b5)

Landed (bl-ccf7): §8.1's narrowing of the path-typed reply fields, and §10's two
transport questions settled. It could not move the read path, because §1.2 and
§4.1 could not both be executed and the tree had already executed §4.1 — a
window that dialled the wire would present a leaf, be identified by *that* name,
be scoped like any remote client and (while the per-client pane document still
stood — bl-f936) read a different one of those, and on an unprovisioned box
would have no read path at all.

**The ruling, 2026-08-14: neither of §9.7's cheap options — the window is a wire
client of localhost.** One boundary, everything through the front door: the real
socket, the real handshake, the real certificate. The in-process transport
bl-ccf7 recommended was declined, so §11's rejection stands unlifted; §4.1 was
narrowed rather than kept, so the collision is dissolved rather than deferred;
and the unprovisioned box is answered by the server's boot performing the same
out-of-channel act the operator's own verb performs, on the operator's own box,
before anything is dialled (§8). Every consequence is recorded where it belongs
— §1.2, §4.1, §7, §8 — rather than here.

**What bl-ae05 landed.**

- `src/wire/provision.rs` — the one `openssl` recipe, and `scripts/wire-certs.sh`
  retired into it. The server's boot mints what a box lacks; `yog wire-certs` is
  the operator's act over the same function.
- `Role::Window` and `registry::WINDOW` — the window's leaf and the identity on
  it, one const spent by the mint and by the seating.
- `src/wire/asker.rs` + `src/wire/link.rs` — the off-frame asker and the frame's
  half of it. The frame declares standing questions and paints what has landed;
  the asker seats the window, dials loopback once per ask at human cadence,
  decodes with `reply::decode` and publishes. Two channels, no lock, and no
  frame-side wait: a dead server costs a surface its content and the window
  nothing.
- `Server::asker` — a window took it, and the server never did. It went with
  the window (bl-7942): what the server hands a seat is a socket.
- The **clients section** (§5) is the first surface painted from a wire reply:
  the roster it renders crossed loopback mTLS, was scoped against the window's
  own registrations, and was decoded like any seat's. Its per-derivation memo
  and the model's in-process `clients()` derivation both went — with the model's
  copy of the presence map, which nothing reads any more.

**What bl-adcb landed, and what it found.**

- Two more surfaces read over the wire. The **ops trail** (§4.2, the §11
  activity accessory's expanded pane) is a `Reply::Ops` bounded by
  `opslog::OPS_TAIL`, which is now the log's one number rather than the
  derivation's private one; the **V4 board** (the §11 balls fold) is a
  `Reply::Board`. `AppModel::ops_rows` and `AppModel::board` went with them —
  neither had a memo, an answer already being the cached fold.
- `src/shell/wire.rs` is the shell's **one spelling** of a wire read. bl-ae05's
  four arms — the answer, the refusal, the honest not-yet, and the wrong-kind
  reply that is a codec defect rather than a state — were written by hand for
  the clients section; restating them per pane would restate the third one
  wrong. A surface now declares its query and picks its payload out of one
  reply variant.
- `src/shell/acceptance/wire.rs` is the **acceptance world's own answerer**: the
  frame's standing questions taken off the `LinkEnd` exactly as the asker takes
  them, decoded by the one codec and answered by `AppModel::answer` — the
  transport stood in for, never a second dispatch, because a fixture mints no
  certificate and binds no port. Without it a migrated surface paints nothing in
  every test, which is a surface with no witness. It pays the **settle-then-render
  shape** out in full: paint (ask), settle, answer, paint (re-declare), settle
  (land), paint. Three passes, and it cannot be fewer — a settle whose frame
  declared nothing drops the answers as no longer standing, which is the same
  rule that makes a collapsed pane free.
- **A migrated read paints the derivation, never the frame's fold** — and that
  is §7.2's own partition (*paint reads the fold, gestures read the derivation*)
  landing on the other side of the line, because a wire read is answered from
  the server's published snapshot like any seat's. The cost is stated rather
  than discovered: the §3.4 pending **echo** and the §7.2 live tail are folds
  the window makes for itself, so a just-fired conversation no longer shows as a
  drone row on the board until the derivation carries it. Optimism is a seat's,
  and a seat that reads over a wire has none — which is a fact bl-4841 inherits
  whole, since an act's receipt is what the echo exists to stand in for.
- **What crosses is the read, not the affordance.** The board's rows crossed;
  `startable`/`resumable`, which build the composer's fire-time inputs the
  click-glue consumes synchronously, did not. That line is the acts ball's, and
  a surface that mixes the two migrates its read half only.

**The residual, as bl-adcb left it: three surfaces read over the wire, the rest
do not, and the acts do not.** This was still scope rather than architecture,
but the remaining reads were **not** more of the same three moves — each was
blocked on one of three named things, and bl-adcb's audit is what found that.
**bl-f297** took the list; what follows is what it landed and what it ruled, and
the three classes are stated in its terms rather than in the audit's, because
two of them dissolved.

**What bl-f297 landed.** Three more surfaces: one of bl-adcb's two unblocked
candidates, one the acts ruling had just unblocked, and one out of a class the
audit had called blocked and which turned out to need a sentence rather than a
mechanism.

- The **§11 Work tab** (§5.1 #32) is a standing `Query::WorkDiff`. Its *two*
  per-snapshot memos went with it — every arm of that read forks `git` against
  a project repo, which is why the in-process version was memoized, and an
  answer is that cached fold refreshed at the asker's cadence instead. The
  listing and the picked file's patch were two reads with two memo keys and are
  now **one question**: the query carries the file, so re-picking asks a
  different question and scrolling asks nothing. An inactive tab declares
  nothing at all, which is the collapsed-pane rule.
- The **marks pane's `Read current`** is the click-time read §9.8 handed back:
  **a standing question with a latch**. The click throws the latch, the pane
  declares `Query::Marks` while it paints, and the branch lands one ask-period
  later. The latch names the *workspace* it was thrown for, never a bare
  `bool` — the focus can move under it, and a latch that could not say which
  workspace it meant would paint one workspace's branch under another's name. It does
  **not** fall on the first answer: a read that switched itself off would be a
  one-shot with a socket behind it, showing the same bytes whether the branch
  moved a second later or not. The `Cli` pair evaporated from the pane and from
  `config_edit::center` above it, which is §9.8's observation reaching the read
  side.
- The **§6 decision queue** behind the desktop escalation is `Query::Attention`,
  and `AppModel::decision_queue` went with it — one accessor fewer, and the
  strip's count, the desktop's ask and a headless `/attention` are now one
  answer rather than one derivation run twice.

**Class 3 dissolved, and the rule it needed is one sentence.** The audit's third
class — *a read with nowhere to paint a refusal, or a consumer that reads it
synchronously* — is empty now, and neither half needed a mechanism.

- The **alert baseline** was the hard half: `alert::announce` folded the queue
  on every frame, and a frame the wire has not answered holds no queue, so
  folding one would read as everything having departed and then, on the next
  answer, as everything arriving at once — the first-boot flood re-armed twice a
  second. The rule: **an unanswered frame is not a reading of the queue, and
  neither is a refusal.** The baseline moves only on a frame that was told
  something, which is the *same* rule that already makes a freshly-opened window
  silent — no observation, no arrival — so the special case dissolved into the
  general path rather than earning a branch. The refusal half answers itself
  with it: this seat has no surface to paint a refusal on, because a
  notification is output and not a pane, so the window stays quiet rather than
  announcing on a guess. Recorded in DESIGN §6, where the baseline's ruling
  lives. What it costs is stated: the fold runs at the asker's cadence rather
  than the frame's, and the focus gate is read on the frame the answer lands.
  A window buried and re-focused inside one ask period folds once instead of
  thirty times, which is a difference no difference detector can feel.
  Its witness was **both directions** (`shell/acceptance/alerts.rs`), because the
  positive one alone would have passed against a seat that never asked: each
  test seeded the baseline with an empty fold first, since with no prior
  observation `announce` returned nothing whatever the frames did. **The fold
  itself is gone** (bl-09ef): the rule above is a seat's to keep, because the
  announcing is — a notification belongs on the box the operator is looking at.
  What this server keeps is the wording (`AttentionKind::says`, carried on the
  queue row's `says` key) and the change signal the baseline is differenced
  against (the §14.1 attention lane).
- The **§9 config family** was smaller than the audit read it as, and that is
  worth recording rather than quietly acting on. Of the five queries the audit
  named (`ReadConfig`, `Lineages`, `Models`, `Providers`, `Marks`) exactly
  **one** was ever a frame-side read: the marks pane's, migrated above. The
  §9.1/§9.2/§9.3 editors do not reach those queries at all — they load their
  bytes directly and their *writes* are the boundary's — so "the config family
  is answered at click time" was true of one surface and a projection onto four.
  Pointing the editors at `ReadConfig`/`Lineages`/`Models`/`Providers` is a real
  and separate migration: it would replace `Editor::load` with an answer, which
  is a change to what a config editor *is* (§9.5's "controls over facts"), not a
  read moved onto a wire.

**Class 1 stands, and the ruling is that it stands.** The viewport folds —
`Query::Conversations`' expanded set and the §11 inspector family's rail **pin**
— stay in process, and §8.5 is **not** amended. Three shapes were weighed:

- **The fold as a query parameter.** It preserves the letter of the ruling — the
  boundary would still *store* no viewport state, the seat spelling its own fold
  in its ask — and it is the shape `visible_conversations(now, expanded)`
  already has. It is refused on §8.5's own sentence: *"Views gain no boundary
  representation, by design."* The parameter **is** the representation; the
  question of whether the server keeps it is a different question, and answering
  the second does not answer the first. The precedent that looks like a
  counter-example is not one: `Query::Files { path }`, `Query::Step { seq }` and
  `Query::WorkDiff { file }` carry a *selection*, and a selection names **which
  thing you are asking about** — it is the question. A fold names **which
  answers you have open**, which is the rendering of an answer already given.
- **The fold becomes a durable pane fact.** Closed already, by DESIGN §5.3's own
  entry on the expanded set: it is keyed one-per-conversation and would accrete
  a stale key for every conversation that ever existed, and mirroring it would
  drag a second instance's list open under the operator's hands. Not re-argued
  here.
- **The answer moves altitude.** The one shape that could work: the boundary
  answers the whole descent **forest** with its per-row rollups, all-collapsed
  being the root subset of it, and each seat renders the rows its own fold makes
  visible. The fold then never crosses, the seat derives nothing (it *selects*),
  and one derivation still serves both seats. This is not smuggled in with a
  migration, because it is a change to `Reply::Conversations`' payload that
  every seat and the codec read — a headless `/conversations` included — and the
  same move on `Reply::Rail` for the pin, plus the pinned `Files` listing that
  no query spells at all. It is a payload ball, not a read-path one, and it is
  where this class goes next.

**Class 1's payload landed, and the class is closed (bl-44e9).** The third shape
was built, and §8.5 is still not amended — the fold stayed seat-side, so *views
gain no boundary representation* is true of the letter and of the spirit.

- **`Reply::Conversations` is the whole descent forest.** `answer::conversations`
  answers every member with its own per-subtree rollups, in paint order, and
  `nav::convs::visible(rows, expanded)` is the seat's pure selection out of it —
  a one-pass depth cut over rows, no snapshot, no recursion. `visible_rows` split
  into `forest_rows` (the derivation) and `visible` (the fold), which is the
  altitude ruling made structural. A seat holding no fold selects the **root
  subset**, which is byte for byte the list this query used to answer, so a
  machine reader that wants the old shape filters `depth == 0` and every existing
  consumer keeps working. **A procedure child is in no row of it** (bl-009a;
  DESIGN §5.1 #8): an agent whose dispatch commit carries litany's
  `Procedure:` trailer leaves the forest with its descent, and the rows above
  it count it in neither `members` nor `direct`. No shape moves — rows leave
  an answer — so neither `PROTOCOL` nor the corpus edition is touched.
- **The §11 list reads it over the wire**, and `AppModel::conversations`,
  `visible_conversations` and `conversation_groups` are gone with it. One seat
  read (`shell::convs`) serves the paint, the ↑/↓ walk and the ← that pages to a
  parent, so the rows on the glass and the rows the keyboard steps cannot be two
  answers. The grouped-by-ball view is `nav::convs::group::group_by_ball` over
  the same folded rows — a partition of a selection, not a second derivation.
- **`Reply::Rail`'s notches carry the budget as a rollup**, not their own spend
  (`Notch::budget`, wire key `budget`), so `rail::pin` reads one field off the
  notch the operator picked instead of summing the prefix. Every field a pin
  shows is now on the answer: the commit and the cut were already, the transcript
  is a prefix of the chat the seat was answered, and the budget is this. The pin
  is a *view* that derives nothing.
- **The pinned `Files` listing is spelled**: `Query::Files` gained
  `at: Option<String>`, and it is a **selection, not a fold** — it names which
  *tree* you are asking about, exactly as `Step { seq }` names which step. Of
  VISION V1.2's four pinnable tabs this is the one whose subject is a different
  tree; the other three read something the seat already holds. Headless it is
  `/files [<path>] [--at <commit>]`, and the window's own pinned tab is the memo
  around that one answer rather than a second spelling of the same two arms.
  **The config tab is the same shape and has no query at all yet** — when it
  gets one it takes `at` for this reason, and that is a residual below rather
  than a decision left open.

**And the §3.4 echo needed an altitude of its own, which is the finding.**
bl-adcb's *"optimism is a seat's, and a seat that reads over a wire has none"* is
true of the board and would have been a silent regression here: the §11 list is
the surface §3.4 exists for, and migrating it read as deleting `bl-915e` — the
operator's typed goal with no representation anywhere in yog until the driver
wrote a branch. The sentence is narrower than it looked, and the ruling is:
**a seat's optimism reaches whatever that seat actually reads.** So the echo has
a second projection beside `echo::compose`'s — `echo::rows::with_echo`, over an
answered list — and both live in the one module, which is `compose`'s own
single-source argument kept. A start with no row yet leads the list, faded, in
the operator's own words; a target already in the answer is *freshened* to the
echo's own age and nothing else moves (the reorder `compose` earns by bumping
`last_action_unix` is deliberately not made — the answer arrives sorted, and a
seat that re-sorted it would be deriving). A `Target::Agent` the answer no longer
carries adds nothing.

**A driven frame settles its own reads, too** (the harness half). §9.8 ruled that
`Screen::run` pays an act's round trip once so the transport does not leak into
every call site; bl-44e9 extended it to the read half for the same reason — a
migrated surface paints an answer that landed a round trip later, so a drive that
only settled acts saw every such surface blank and a beat asserting a row is
*there* would have been red for the transport's reason rather than the window's.
The loop settles to a fixed point on `AppModel::awaiting` — *is any standing
question still unanswered* — because a `Link` may never be settled twice without
a frame between (the second declares nothing and drops every answer), so a landed
read costs the two extra passes `wire::wired` spells out and cannot cost fewer.
A frame that asked nothing new pays none of it.

**Class 2 stands unchanged, and bl-44e9 found what it is really blocked on.**
`Reply::Workspaces` carries no path (§8.1's ruling), and the tab bar's every
entry is a **focus target** — `nav::tabs::Tab` holds the `PathBuf` a click, a pin
toggle and the §3.6 delete seat all spend. It could be made to *paint* off a
reply tomorrow by resolving each name through `Snapshot::ws_name`/`ws_path` at
the seat's door, and that is exactly the shape to refuse: the seat would be
joining a wire answer back against the server's own in-process table, which is
two sources for one fact and worse than not having migrated. The honest change is
the wide one — focus held by **name**, resolved at the doors that need a path.

It was attacked and put down, and the reason is worth more than the refactor
would have been. **A name resolves against the enumeration, and the §3.4 raise
focuses a workspace the enumeration does not carry yet.** `Snapshot::ws_path`
answers over the published `workspaces` set; a `litany new` that has just
returned is a workspace the derivation has not read. Today the frame holds the path
and the composer's bare rung fires into the workspace that was just raised
(bl-9acf's whole fix); name-keyed, that focus would be unresolvable for as long
as one derivation takes, and Enter in that window would fire into the *previous*
workspace. Re-deriving the enumeration synchronously at the raise, or holding the
raised workspace as a claim until the world catches up (the §3.4 start claim's own
shape, one noun up), are the two answers — and picking between them is design,
not a refactor, so it is its own ball. Note that it is **not** dissolved by
migrating the tab bar: the server resolves the same name against the same
snapshot and refuses for the same reason.

**Class 2's prerequisite landed, and the raise was answered by the claim
(bl-7407).** `Focus::ws` is the §3.1 name — the wire spelling — `nav::tabs::Tab`
carries no path at all, and `selected` compares names. The synchronous re-derive
was refused: it puts a disk walk on the receipt path, and it is a special case
where a general shape already exists.

- **The claim is the §3.4 start claim's shape one noun up, and it is one
  mechanism rather than two** (`src/app/raise.rs`). Same holder — per-instance
  RAM on the model (§13.1) — same retirement predicate, *the derivation shows
  it*, and the **same seam**: `echo::compose` is *"the one place snapshot and the
  non-derived facts meet… a third such fact is a third argument here rather than
  a third mechanism"*, and the raised workspace is that third argument. The two stay
  two *values* because a raise carries no message and a send raises no workspace.
  Every landed `Prepare` claims — the raise, ▶ Continue's own claimant workspace, the
  bootstrap — and a start into an enumerated workspace is simply the claim
  retired the instant it is made, which is one rule instead of a raise/re-focus
  branch. bl-9acf's invariant is held by
  `app::balls::tests::prepare::a_raise_focuses_the_raised_workspace_and_retargets_the_bare_rung`
  (the bare rung resolves into the workspace just raised) and, end to end through the
  real window, by `shell::acceptance::raise`.
- **Folding beats resolving per door, and that is what keeps it one source.**
  The claim is folded into the snapshot the frame paints, so `ws_path`, the tab
  bar, the centre pane and the composer read the *same* enumerated set and none
  of them knows a claim exists. It is retired ahead of the fold, so the painted
  set can never carry one workspace twice — which matters, `by_leaf` refusing an
  ambiguous name.
- **The doors that still need a path are named and few**:
  `AppModel::workspace_path` (the one resolver, `by_leaf` over the painted
  enumeration — the server's own rule, so the two directions cannot disagree),
  `focused_workspace` above it, the pin toggle (`ui.json` keys pins by path,
  durable state whose re-keying is its own migration, so `toggle_pin` takes a
  name and resolves at the click), and the §3.6 delete dialog. `focus_agent`
  keeps taking a path because the acknowledgement it writes is keyed by one and
  the caller holds it already.
- **Two things dissolved rather than moved.** `focused_ws_name` was a leaf
  derivation off a held path and is now the focus verbatim; `startup_focus`
  answers a name while still *ranking* by path, so §4.1's derived-path order is
  unchanged.
- **What this does not do**: the tab bar still paints from the in-process
  enumeration. The refused shape — painting off a `Reply::Workspaces` while
  joining each name back through the server's own table — is now the only thing
  standing between it and the wire, and the join is gone from the seat, so the
  migration is scope.

`Prepared::binding` stays named for the condition it always had (*once one seat's
read path is the only read path*), which bl-44e9 does not reach — the composer's
own reads are not migrated.

**Search was re-assessed and is no longer an unblocked candidate.** bl-adcb
named it one, and that reading predates §9.8. The asker's pass is **serial over
the standing set**, and §9.8 put acts on a thread of their own precisely because
*"an act runs as long as the verb behind it, so posting it on the asker's thread
would stall every standing read for the duration"*. `Query::Search` walks every
transcript in the world; a standing question is re-asked every `ASK_PERIOD`, so
riding the asker as written turns a once-per-ask walk into a 2 Hz one **and**
puts it in front of every other surface's answer. That is the poster's own
ruling pointed at a read. Two shapes remain and neither is "retire a mechanism":
give the asker a second lane for long reads (which is the poster, renamed), or
point the existing `Searcher` thread at the wire — it stays a thread, justified
by exactly the argument above, and what changes is that its read crosses the
boundary instead of running in process. The second is the smaller and is the one
to take; the win is `§1.2` compliance, not one fewer thread.

**Landed (bl-44e9), as ruled.** `Searcher` holds a seat rather than a snapshot
cell and asks `Query::Search` over the wire; it is minted by `Server::searcher`
beside the asker and the poster, on the same window leaf and the same failure
condition, and rides `WindowWire` as its third half. Two consequences are stated
rather than discovered. **A refusal is an unreadable source** — `Found` already
carries *"each unreadable source, named with why"*, which is exactly what the
server's sentence is, so a refused search paints the reason and never reads as
*no matches*; no new state and no second pane. And **the abandon predicate went
with the walk**: in process a superseded search stopped mid-walk, and over the
wire the server finishes what it was asked while the answer for a question nobody
is asking any more is dropped on publish. The cost is one wasted walk on the
server; the alternative is a cancel the boundary would have to carry, which is a
mechanism for an optimisation.

**The residual, as bl-44e9 leaves it.** The payload work is done and two more
surfaces crossed; what is left is scope with one exception, and the exception is
named rather than open.

- ~~The §11 inspector family is still read in process~~ — **landed, bl-13f9**,
  below.
- ~~The config tab has no query~~ — **spelled, bl-13f9**, below.
- ~~The Files preview reads its own two arms~~ — **dissolved, bl-13f9**, below.
- **The workspace tab bar** (class 2) — ~~blocked on the raise's unenumerated
  focus~~ **unblocked, bl-7407**: focus is a name and the raise holds a claim, so
  what is left is the migration itself.
- **The §9 config editors' own loads**, which were never one of the three classes
  (bl-f297's ruling: pointing them at `ReadConfig`/`Lineages`/`Models`/
  `Providers` changes what a config editor *is*, and is a separate design).
- ~~The seat's own `Query::Agent`~~ — **closed, bl-48ae**, below.

Nothing in that list is blocked on a decision that has not now been taken; each
is blocked on work whose shape is named.

**And the list is a list of NAMED SURFACES, which is worth saying out loud**
(bl-48ae). Every one bl-adcb's audit enumerated has now crossed or been ruled
on, and it would be easy to read that as *the window reads over the wire*. It is
not what any of these balls established. What is still derived in process is the
§11 **accessory** tail nobody put on the list: the header's live mark
(`mark_seats`) and the bottom in-flight strip (`flight_strip`), the §3.2/§3.5
ball and spend family (`conversation_ball`, `ws_balls`, `ball_spend`,
`conversation_spend`, `conversation_context`, `focused_join`, `bound_ball`,
`roster_ball_rows`), the composer's pending listing (`focused_pending`) and its
§3.3 title table (`agent_titles`), the §2.2 lineage tip (`config_tip`), the §3.6
and §8.4 fire-time gates (`delete_confirmation`, `agent_delete_confirmation`,
`move_targets`, `conversation_names`), and the altitude-0 chrome
(`tab_bar`, `strip_total`, `activity`, `staleness`, `has_alarms`). None of them
is blocked and none of them is a ruling — each is a `Reply` that does not exist
yet — but a residual that says *three surfaces plus scope* while thirty
accessors fold the snapshot on the paint thread is a doc that has stopped being
true. (**Seven of that list crossed in bl-296f and needed no new query at all;
that block, and what is left of this list, are below.**) The **affordance**
half is deliberately not on that list: `startable` /
`resumable` and the composer's fire-time inputs are the acts side of bl-adcb's
own line (*what crosses is the read, not the affordance*).

**The §11 inspector family crossed, and the config tab got its query
(bl-13f9).** Six tab reads — transcript, steps, one step's records, the worktree
listing, the spine, the mail — plus the seventh the pin needed and nobody had
spelled. The window's Altitude-2 pane derives nothing at all now; what is left in
`shell/inspector` is which tab is open and the pin.

- **The four memos went with the accessors** (`tx_memo`, `steps_memo`,
  `rail_memo`, `files_memo`), which is bl-adcb's rule paid in full: an answer
  *is* the cached fold, refreshed at the asker's cadence rather than the
  derivation's, so a memo in front of one is a second cache over one fact. Two
  seats outside the inspector read the same two questions — the centre's
  auth/wound banners want the steps view, the composer's ↑ recall wants the
  transcript — and pay nothing for them: a standing question is keyed by its own
  encoded envelope, so two callers are one ask. What is left in
  `shell/ram/inspector.rs` is the V2 fork composer's choices, whose subject is a
  draft's input rather than a §11 read.
- **The Files preview's seat-side branch dissolved rather than moving.**
  `Query::Files` carries the path *and* the tree, so one ask answers the listing
  and the picked file's bytes at whichever commit the pin names. Its cost was a
  **selection change**: `Ephemera::files_sel` is the entry's path now, not its
  row index, because the number would index a listing that landed a round trip
  ago. That is `work_sel`'s own shape one tab over, and it is the general rule
  for a selection that is a query's parameter.
- **The config tab is `Query::Governing { workspace, agent, at }`**, all three
  serializations plus a help page, answered by `answer::inspector::governing`.
  `at` is the `Files` shape and for the same reason — it names *which commit*,
  which is the question and not the view — and absent it is the agent's own tip,
  resolved server-side off the published snapshot so no seat has to know one
  before it may ask. It is the family's one read that **refuses** where its
  siblings answer absent: the derivation is a walk of the workspace's git and
  fails as `Lineages` fails, and "this conversation has no policy" is never a
  reading. Headless it is `/governing [--at <commit>]`.

  **The query survives the follow-the-tip ruling; what it *answers* inverted**
  (yog bl-e654, upstream bl-403b/bl-e580, operator ruling 2026-09-01). The
  address, the `at` selection and the refusal are untouched. The answer is no
  longer the commit an agent is frozen on but the commit it **resolves**: DESIGN
  §5.1 #17's followed-or-held derivation, where the fork's governing commit is
  the input and the lineage's current tip is the answer. So the reply's shape
  changed with it — the `"branch"` key, which used to say *the tip of the one
  lineage this frozen commit happens to head*, is now **`"follows"`**: the name
  of the lineage the conversation resolves, or `null` where it is held — beside
  **`"diverged_lineages"`**, an integer that is `0` when followed and the count
  of distinct config tips reaching the fork commit when held. One shape says
  both arms, because a `null` name with a non-zero count is exactly what held
  means. A seat renders it through `GoverningConfig::label()`'s two wordings and
  composes no sentence of its own; nothing here reads litany's stderr notice,
  and DESIGN §9.4 says why that is a rule and not an oversight.
- **The pin stayed seat-side and §8.5 is still unamended.** Every field it shows
  is on an answer (bl-44e9's altitude work), so `shell/inspector/rail.rs` is two
  selections and nothing else: pick a notch out of the landed spine, cut the
  landed transcript in front of it. Of VISION V1.2's four pinnable tabs, the two
  whose subject really is a *different tree* now name that tree as a query
  parameter; the other two fold over answers the seat already holds.
- **A pane declares several questions, so refusals are collected distinct**
  (`shell::wire::Said`). The family shares one address, so an unresolvable
  workspace refuses every one of them in the same sentence — five copies of which
  is a report about the transport, where one is content.

**The live tail went half a second old at the seat, the follow-stream
graduation was declined — and the operator reversed that decline.** Both halves
are kept, because the second is only readable against the first.

*What bl-13f9 ruled.* bl-ccf7 named the §7.2 live tail the one follow-class
candidate, and this migration is where it would have paid. It did not, and the
reasoning was the ruling rather than the scope. The fold itself is unmoved —
`inspector::live_tail` is still the boundary's (bl-6233), so the two seats cannot
describe one moment differently — but the frame used to re-fold it off the
rendered snapshot every paint and now reads it at `ASK_PERIOD`, so streamed text
arrives as one row per half second rather than as characters. That is legible:
500 ms is the cadence the whole window already reads at, and a model's output is
prose a person reads, not a machine polling a machine — which is REMOTE §10's own
criterion for minting a held connection, and it is not met. Taking the
graduation would cost a **second lane on the asker**, because the asker's pass is
serial over the standing set and a held read would stall every other surface for
its duration — which is the poster, renamed (§9.7 already refused exactly that
for `Query::Search`). A mechanism for a legibility optimisation is the wrong
trade; if the tail ever needs to be smoother, the lane is the ball, not the
migration.

*The reversal (operator ruling 2026-08-22, bl-73e7).* **Streamed model output
must reach the glass at write cadence.** The decline turned on a judgement about
legibility — that half a second of prose arriving as one row reads the same as
prose arriving as characters — and the operator, who is the party the judgement
was about, ruled it wrong. §10's criterion is *"when a surface needs a rate an
operator could not read at"*, and by that ruling the streaming tail is such a
surface: watching a model think is watching it write, and a row that appears
whole says nothing about whether anything is happening. So the lane was minted
exactly as §10 priced it and exactly as the paragraph above says it would have
to be — **the ball, not the migration**, which is why nothing above is retracted.
Everything the decline said about the *cost* was correct and was paid:

- **`Query::Follow` is the second follow-class read**, and the first whose
  subject is the world rather than a queue. The server answers it with a frame
  per growth of the open `response.json` and no terminator until the stream
  closes at the step boundary. No wire change, no framing change, no new
  dependency: §3's *"a follow-class read is the general path with more frames"*,
  spent for the first time — until this ball, `Query::Invocations` was
  follow-class and still answered exactly one frame.
- **The lane is a second connection and a second thread** (`src/wire/lane.rs`),
  beside the asker and never inside it, because the asker's pass is serial and
  the paragraph above is right that a held read in it would stall every other
  surface. Re-ask is the whole reconnect ladder.
- **The pull path stays, and stays load-bearing.** `Query::Transcript` still
  folds the tail at `ASK_PERIOD`. A lane that is down, one whose stream just
  ended, and a window with no wire at all are one state at the seat: the chat is
  exactly what this migration left. The lane may fail without the chat failing,
  which is the only reason it is worth having.
- **The fold is untouched.** `inspector::live_tail` still decides whether there
  *is* a tail; what the lane adds is where the bytes are read from — the suffix
  on the writer's schedule rather than the whole file on the worker's — and the
  two agree by `Stream::absorb`'s contract, pinned by a test that folds the same
  bytes both ways.
- **What it cost that the decline did not price**: `Answerer::answer` hands back
  an iterator rather than a `Vec`. A materialized list has to be finished before
  its first frame can be written, so a read that answers *as the world changes*
  could not be one. That is the whole of the wire change, and it is a signature.

*And what the reversal did NOT cost, stated because §10 priced these too*:
per-request identity is unchanged (a held read is **one** request, and its scope
is spent at connect exactly as a one-frame answer's is), there is no
connection-scoped identity, no liveness protocol and no reconnect ladder beyond
re-asking. The pull model stays the rule for every human-cadence read; this is
one surface, named.

**A drive settles to a fixed point in one place now** (`World::drain`). bl-44e9
put that loop in `Screen::run`; the whole-window paint driver (`acceptance::mod`'s
`painted`) still counted three passes, and three stopped being enough the moment a
read *chained* — the step drill-in's sequence name is picked out of the step list
that landed, so its own question is not even declared until the pass that answers
the list. Two facts came out of writing it and both are stated rather than
rediscovered: a `Link` may never be settled twice without a frame between (the
second declares nothing and drops every answer), and a **fresh** `egui::Context`
measures before it paints — it sizes a content-sized panel and culls a scroll area
against the previous frame's rect, so the §11 chat read off the frame its answer
arrived on is read off an unmeasured layout. `painted` therefore pre-rolls two
frames, drains, and reads the frame after; `Screen` needs no pre-roll, its context
being persistent across the drive.

**What bl-13f9 did NOT take, and why it is a ruling and not scope** — *closed
by bl-48ae, below.* The seat's own `Query::Agent` —
`AppModel::focused_conversation` — stayed in process. It is
not a §11 tab read: it is the *selection's* own view, and its consumers are
frame-synchronous in a way the tab reads are not. The composer's target line names
the conversation off it (a name that blinked between "start a conversation" and
the real one for a round trip would be a regression, not a cost), the §11 focus
walk unfolds a selected member's ancestors off it (an unfold that lags the
selection by an ask period is the visible-selection invariant broken), and two act
gates read it at click time (`x` stops the selection iff `seat.stoppable`). Three
of its seven callers hold `&AppModel` rather than `&mut`, so migrating it is a
signature cascade *and* a rendering ruling about what a seat shows between the
click and the answer. That is bl-f297's dissolved class 3 — *a consumer that reads
it synchronously* — reappearing at a different noun, and it wanted the ruling
first. It was the residual that ball left, and it was filed as **bl-48ae**.

**The seat's own read is gone, and it did not become a question (bl-48ae).**
The ruling is a **split by who needs it when**, and the two shapes bl-48ae
weighed against it are recorded as declined: a *latch* (bl-f297's marks-pane
shape) answers the gates and answers neither the name nor the unfold, both of
which are wanted on the frame the selection changes; and a seat *holding its
last answer* under the new selection's name — a surface that lies for half a
second — is worse than one that is blank. What made a third shape available is
that the payload work had already been done: since bl-44e9 `Query::Conversations`
lands the **whole descent forest** with per-row rollups, and a `ConvRow` has
carried the §8.2 gates since bl-1eb0. So the frame-synchronous half was never a
wire read at all — it is a *selection out of an answer the §11 list is already
holding*.

- **`nav::convs::selection` is `visible`'s sibling** and the same kind of thing:
  a pure fold over an answered forest, `visible` keyed by which rows are open and
  this one by which row is picked. The composer's `→ message <name>` line, §11's
  ancestor unfold (`shell::focus::ancestors`), `x`'s `stoppable` and the §3.6
  danger row's root all come off it, in the frame the selection changed, with no
  new ask and nothing latched. Depth *is* the parentage — the answer is
  pre-order, so a row's ancestors are exactly the shallower rows above it, which
  is `parent_of`'s own rule iterated to the root — and `answer::agent`'s
  *absence is a value, not a refusal* ruling is kept verbatim at this altitude.
- **Nothing was added to `ConvRow`, and nothing was taken off `AgentView`.** The
  ball's fallback was a payload move; it was not needed for the four consumers
  that forced the ruling, and it would have been wrong for the residue. What the
  forest does not answer is `tip`, `marks` and `nudgeable` — facts about
  **one agent** rather than about the list, one of them a git oid, and putting it on every row of a workspace's forest
  to serve the one row that is selected is the altitude mistake `ConvRow`'s own
  definition (*the projection of one subtree to what the list paints*) exists to
  prevent. They ride a standing `Query::Agent` at the seat — the first window
  consumer that query has ever had.
- **The parity is pinned, because two projections of one derivation are two
  facts waiting to disagree.**
  `boundary::answer::agent::tests::the_forest_answers_every_fact_the_seat_reads_off_the_selection`
  asserts all nine shared fields equal between `answer::agent` and
  `nav::convs::selection` over a root, a member and an id nothing carries. That
  is what licenses the split: the two answers are one derivation, projected
  twice, and a change to either that moved them apart reddens.
- **The rendering ruling, stated once so no later reader re-derives it: a fact
  that gates a gesture is read off the forest; a fact that only paints may land
  an ask period later.** Everything on the `Query::Agent` side paints an
  affordance rather than judging one — an unpainted button cannot refuse a
  click — so a freshly-selected conversation shows its §6 marks, its §9.4 model
  row and its `Nudge` button half a second after its name. That is the same beat
  the transcript beside them has kept since bl-13f9, and it is the general rule
  at one more surface rather than a case of its own.
- **`AppModel::focused_conversation` is deleted, and the subtraction is the
  proof** (bl-1747's precedent). Its seven callers took the split; three of them
  (`shell::{focus,delete_agent,settings}`) took `&mut AppModel` with it, which is
  what a read that crosses the boundary costs a signature and is the cascade the
  ball named. `src/shell/seat.rs` is the one place either half is spelled.
- **Four bespoke acceptance drivers learned the harness ruling** (§9.8's, as
  bl-44e9 extended it to reads): `settings`, `drift`, `inbox_composer` and
  `one_rendering` each ran their own counted frames and settled no wire, so a
  seat whose subject is now an answer painted nothing in them. They pre-roll and
  then `World::drain` to a fixed point like `acceptance::painted` does. A driver
  that counts frames is fine; one that counts frames *and* reads a migrated
  surface is not.
- **One ast-grep rule gained a carve-out, keyed to the enum path rather than to
  a file.** `no-engine-tree-in-paint` forbade paint code naming `GitTree`/
  `Agent`/`CommitNode`, and `Query::Agent` / `Reply::Agent` are the words a seat
  writes to declare *a payload the codec spells in both directions* — so the
  exception matched only an identifier whose scoped parent's path was `Query` or
  `Reply`. The rule is retired with the paint layer (bl-7942); the distinction
  it drew is the one this section is about, and it survives as the shape of the
  reply vocabulary rather than as a lint.

**The accessory tail, part one: the folds that needed no question (bl-296f).**
Seven of the tail's accessors are gone and the boundary gained **no new
query**, which is the finding rather than the scope. The tail was filed as
*"each a `Reply` that does not exist yet"*, and for these seven that reading was
wrong: the facts were already on answers this window had landed, and what was
missing was a seat willing to read them there. Where a payload grew it grew by
**one field on an existing answer**, never by a question of its own.

- **The §11 tab bar and the attention strip are one `Query::Workspaces`, and
  class 2 is closed.** `WsRow` gained the §4.1 **pin rank** — `pinned:
  Option<usize>`, its place in the durable pin list, absent-not-null so rank 0
  is not read as unpinned — and `nav::tabs::build` now folds the answered rows
  rather than a snapshot: `Item` is deleted, the bar has no path in it anywhere,
  and `strip_total` beside it is the same rows summed. The **rank** rather than
  a flag is the whole of why no join is left at the seat: hoisting in pin order
  off a boolean would mean re-reading `ui.json` to sort, which is the seat
  joining an answer back against the server's own document — bl-7407's refused
  shape reappearing at the field it was refused for. A pin is lawful on the wire
  where the §11 expanded set is not, and the test is DESIGN §5.3's own: a pin is
  **durable operator state**, living in the document whose §6 acknowledgements
  this row's `attention` already folds, where a fold is a viewport's.
  A **stale pin key dissolves** rather than being skipped — a key naming no
  enumerated workspace ranks no row, so the seat has nothing to drop.
- **The §3.4 raise claim needed a second projection, exactly as the echo did.**
  Migrating the bar re-opened bl-9acf on the first run: a workspace `litany new` has
  just founded is in no answer for as long as one derivation takes, so it wore
  no tab and its name resolved to nothing, and the composer's bare Enter would
  fire into the previous workspace. bl-44e9's ruling covers it verbatim — *a seat's
  optimism reaches whatever that seat actually reads* — so `AppModel::raised_rows`
  is `echo::rows::with_echo`'s shape one noun up, folding the claim into an
  answered listing. It cannot double-count: the claim is retired against the
  same derivation the answer is made from.
- **The activity chip and its Dismiss fold the trail they summarize.** The chip's
  counts were an in-process fold over the window's own snapshot while the rows
  under them came off the wire — two readings of one tail, and the one number an
  operator could catch lying. `activity`/`has_alarms` are gone; the seat folds
  `Query::Ops` with `opslog::activity`, and *alarming* is now a method on the
  summary so the ichor and the button cannot come apart. The question therefore
  stands whenever the chip paints, which is every frame; expanding the trail
  asks nothing new, a standing question being keyed by its own envelope.
- **The live mark and the in-flight strip are fields on `Query::Agent`.**
  `AgentView` gained `seats` (§5.1 #28b, one entry per agent in the conversation
  with what it is doing) and `strip` (§5.1 #28's characteristics), so the §11
  header's marks, its mark and the bottom strip are **one ask**. They ride the
  per-agent answer rather than `ConvRow` for bl-48ae's own reason: a per-agent
  activity list on every row of a workspace's forest, to serve the one row that
  is selected, is the altitude mistake `ConvRow`'s definition exists to prevent.
  The **cost is stated**: the strip's elapsed segment is stamped when the answer
  is derived rather than re-rendered per frame, so it advances at `ASK_PERIOD`
  — bl-13f9's live-tail ruling at a coarser unit, a figure that ticks in seconds
  read at half-second cadence.
- **The header's conversation ball was already on the row.** `ConvRow::ball` has
  carried the §3.3 stamp resolved through the §3.5 join since the list was
  written, so `conversation_ball` and the `resolve_conv_ball` behind it were a
  second read of an answered fact. It is `Selection::ball` now — the one field
  of that fold with no `AgentView` twin, deliberately, since a second copy on the
  per-agent answer is precisely the disagreement the parity test exists to catch.
  It lands in the frame the selection changes, which is where the ball line
  belongs: it sits under the name, and arriving late would read as belonging to
  the previous conversation.
- **One more bespoke driver learned the harness ruling** (`acceptance::bands`),
  for bl-48ae's reason at the fifth site: it counted frames and censused which
  bands each window size seats, and the strip's subject is an answer now, so the
  band it exists to place was missing for the transport's reason. It drains to a
  fixed point like the rest.

**The residual, as bl-296f leaves it, and it is the accessory tail minus the
seven above** — filed whole as **bl-b4b5**, and closed by it below.

- **The §3.2/§3.5 ball-and-spend family** — `ws_balls`, `roster_ball_rows`,
  `bound_ball`, `focused_join`, `ball_spend`, `conversation_spend`,
  `conversation_context`. The altitude is the open question and it is worth
  taking as one: `Query::Balls` already answers the join rows, but it answers
  them **path-typed** (`JoinRow` carries `project` and `workspace` as
  `PathBuf`s — §8.1's list did not reach them), so a seat holding a §3.1 *name*
  cannot select its workspace's balls out of that answer without the join
  bl-7407 refused. So this group is one workspace-addressed question answering
  the bound balls with their figures, not eight small ones, and the §8.1
  narrowing of `JoinRow` rides with it. The two conversation-scoped figures
  (`conversation_spend`, `conversation_context`) are `AgentView`'s shape — facts
  about one subtree, like `flight` and now `strip`, and since bl-131d about the
  subtree the answer NAMES: both were folded over the selection's *root*, so a
  dispatched subagent's `/agent` reported its parent's totals byte for byte
  under `attribution {count: 1, kind: "conversations"}` — an answer whose
  subject and whose number were different things, with nothing saying so.
- **The §3.6/§8.4 fire-time gates** — `delete_confirmation`,
  `agent_delete_confirmation`, `move_targets`, `conversation_names`. The
  rendering split is already exact and must stay so: the chokepoint re-derives
  every confirmation **fail-closed** at fire (§9.8, bl-1747), so the seat's copy
  is a painted affordance and may land an ask period late — which is what makes
  these ordinary reads rather than a class of their own.
- **The misc singles** — `focused_pending` (the composer's §5.1 #11 queue),
  `agent_titles` (the §3.3 table a seat resolves a *third party* against), and
  `config_tip` (the §2.2 lineage tip the §9.4 row's **apart** clause reads —
  what a conversation's followed commit is compared against, since bl-e654).
- **`staleness`, and the one thing in the tail that is not scope.** The §7.2
  staleness line is the age of `Snapshot::derived_at`, an `Instant`; the
  chokepoint takes `now_unix`, an `i64` minted at the process boundary
  precisely so every derivation is deterministic under test. So this read cannot
  be answered without the snapshot carrying its completion as a **wall-clock
  stamp**, which is a payload-and-clock change rather than a read migration, and
  `growth_note` beside it is painted in the same two-line loop and moves with it.

**The accessory tail, part two: the tail is empty (bl-b4b5).** Every accessor
above is gone, the boundary gained **one** query, and the finding is the ratio:
of four groups, three were folds over answers this window was already holding
and only one was a question nobody had asked. Where a payload grew it grew by a
field, which is bl-296f's own rule applied a second time.

- **The ball-and-spend family is one workspace-addressed question**
  (`Query::WorkspaceBalls { workspace }`), and the eight accessors were never
  eight questions. The answer is the §11 balls section's whole content — every
  ball the workspace holds, with its badge, its project, its claimant and **its
  §3.5 figure** — and `roster_ball_rows` / `bound_ball` are pure selections out
  of it (`nav::balls`), exactly as `visible` and `selection` are selections out
  of the forest. The figure rides the row rather than earning a read of its own
  because it is a filter over the very `Snapshot::bills` walk the listing is made
  from: asking separately would be the two-readings-of-one-derivation defect
  bl-296f closed at the activity chip. The two conversation-scoped figures are
  fields on `AgentView`, for `seats`/`strip`'s reason, and they land an ask
  period after the name like everything else on that answer.
- **`JoinRow` says names now, and the last path-typed payload field but one is
  gone** (§8.1). `project` is the §5.1 #1 wire name and `workspace` the §3.1
  leaf — the *same two words* `Action::Ball`'s own `Close`/`Assign` already take — so
  the seat's ball row hands its verbs a name it was answered rather than a path
  it resolved, and `Reply::Balls` is finally readable by a client that holds no
  world. `BoardRow` narrowed with it (it copies both fields off the join), and
  `delete::Claim` did too, which is what let the §3.6 confirmation become
  buildable by a seat at all. The server resolves either back through
  `Snapshot::project_path` / `ws_path`, the one seam that owns the round trip.
- **The fire-time gates needed no query, and that is the finding.** Every one
  was already answered: `move_targets` is the enumeration minus the holder
  (`nav::tabs::move_targets`), the §3.6 scope is `WsRow`'s own `kind`, the
  workspace confirmation is the enumeration + the descent forest + the balls
  listing folded into the *same* `Confirmation` type the chokepoint gates on
  (`delete::confirmation_of_rows`), the conversation one is the forest's own
  subtree run (`delete::agent::confirmation_of_rows`), and the §3.3 occupied set
  is every answered row's stored name. Two constructors, one type, one
  `armed`/`refused` — a second type would have been two representations of one
  gate. **The chokepoint's re-derivation is untouched and stays authoritative**;
  what moved is the painted affordance, and it may be an ask period behind
  because an unpainted button cannot refuse a click.
- **The misc singles split the same way.** `agent_titles` is `Titles::of_rows`
  over the landed forest — a row's `display` *is* the ladder's answer for its own
  agent, so the answered list already carried the table. `focused_pending` is
  `Query::Inbox`' answer, which is the §11 Inbox tab's own standing question, so
  the composer and the tab are one ask; it re-reads the deposit directory where
  the accessor folded the tree's gathered copy, which is the same rows one
  derivation fresher. And `config_tip` — bl-1eb0's named residual — became a
  **field on `WsRow`**: the §2.2 lineage tip is a fact about a *workspace*
  exactly as `running` is, and `Query::Workspaces` is the question that answers
  those. Its altitude objection does not apply, since this is not a per-agent
  fact pushed onto every row of a list to serve one.
- **The §3.4 echo needed a third projection, for bl-44e9's reason a third
  time.** The composer's queue reads an answer now, and `echo::compose`'s fold
  lands on the *snapshot* — so a typed message would have vanished for an ask
  period between Enter and the deposit file, which is the §11 faded-send ruling
  deleted at the one surface it exists for. `AppModel::echoed_pending` folds the
  echo's deposit onto the answered listing; all three projections stay in the one
  module, which is `compose`'s own single-source argument kept.
- **The staleness stamp is the payload-and-clock change the ball named, and it
  is a subtraction.** `Snapshot::derived_at` was an `Instant`; it is
  `derived_at_unix` now — one stamp, in the unit both ends of the wire speak
  (DESIGN §7.2). The two §7.2 lines then ride `Query::Workspaces`' answer beside
  the rows, because that is the one read every window makes every frame and the
  currency of an answer costs it nothing to say; a question of its own would have
  bought a round trip per ask period for two lines that are usually absent. They
  cross as the **rendered** lines for `FlightStrip::facts`' reason: the wording
  is one derivation's, over a bound the operator tunes in `cadence.yaml`, and a
  wire spelling of the parts would be a second place that decides when a
  derivation is late.
- **A test double had to grow a wall clock, and the reason is the ruling.**
  `FakeClock::stamp` is the opaque `"TS"` sentinel every ops assertion spells, so
  the default `Clock::unix` would have pinned every derivation's completion at
  epoch zero and no §7.2 staleness line could ever be observed under a clock the
  test moves. The fake answers `unix` from its own advanceable instant instead —
  epoch-relative, because every reader of it computes a *difference*.
- **One more driver pair learned the harness ruling, and a second kind of
  settle appeared beside it.** `acceptance::painted` and `inbox_composer::Frames`
  both drain the wire already; what they did not settle is the composer's fold
  line, which is last frame's *painted* content height eased over `i.time`
  (bl-929d) and therefore changes on the frame the inbox answer lands — after
  the drain's fixed point. Both now run trailing **clock** frames. `Frames`
  settles the wire between them because its beats deposit between settles;
  `painted` deliberately does not, because a settle on a frame the steps answer
  has not reached reads as *not wounded* and closes the §7.3 grace window
  (`app::grace`).

**What is left of §9.7, in full.** Two residuals, and neither is scope:

- **The §9 config editors' own loads**, which were never one of the three
  classes (bl-f297's ruling: pointing them at `ReadConfig`/`Lineages`/`Models`/
  `Providers` changes what a config editor *is*, and is a separate design).
- **`Prepared::binding` stays a path** (§8.1's ruling, unchanged), affordable to
  dissolve only once one seat's read path is the *only* read path — and the
  composer's own fire-time inputs (`startable`/`resumable`, the §8.5 line
  context) are the acts side of bl-adcb's line, which no read ball reaches.

Everything else the read path ever named has crossed, been folded, or been
ruled on.

- ~~Gestures are still dispatched in process~~ — **the design and the first
  group landed, §9.8** (bl-4841). An act is a declaration whose receipt lands
  later, under a ticket the frame mints; thirteen gestures cross the wire and
  four are left, each named there with the frame-side fact its receipt gates.
  `AppModel::dispatch` stayed until those four moved; **bl-1747 moved them and
  deleted it** (§9.8), so the window's dialogue is wire-only in full.
- **`Prepared::binding` stays a path** (§8.1's ruling, unchanged, re-checked
  bl-44e9). The shape that dissolves it — `Prepared` becoming opaque to the seat
  — is affordable only once one seat's read path is the *only* read path, and the
  composer is not migrated yet. It is a disclosure of a server-side directory
  name to a seat already told the workspace it belongs to, and it stays bounded
  and stated.
- ~~Search rides a snapshot of its own~~ — **landed, bl-44e9**: the `Searcher`
  asks the server.

### 9.8 The acts, and the receipt that lands later (bl-4841, closed bl-1747)

§9.7 moved the window's *reads* onto the wire and left its *acts* where they
were: every gesture still went through `AppModel::dispatch`, the in-process
`boundary::dispatch` over this instance's own `ui.json` — the second execution
path §1.2 exists to refuse, and the larger half of the residual by volume. It
could not simply be re-pointed, because the click-glue read each act's `Reply`
**synchronously** and branched on it in the same frame, and a frame may never
wait on a socket. Four questions were answered before anything was built.

**1. The receipt's identity is a minted ticket, and could not be anything else.**
The read path keys a standing question by its own encoded envelope, because
asking twice is asking once. An act cannot borrow that rule: a gesture is not
idempotent — two clicks of Nudge are two nudges — and a resend is never free, so
nothing about an act's own bytes can be its handle. Something has to *mint* one.
It is a `Ticket`: a number from a counter the frame owns, minted at the send,
spent at the read, and mintable by nothing else. What makes it survive the
repaints between the two is that the surface holds it in **its own RAM**, beside
the status line it already held across frames — the frame it was clicked in is
long gone by then.

It is deliberately **not** bl-024b's invocation id. That handle names a slot in
the server's mailbox: a fact about the world for the seconds a tool takes,
readable by the client that posted it, swept after an hour. A receipt is a fact
about *this window between two frames* — it never crosses the wire, and nothing
but the frame that minted it can name it.

**Every ticket earns exactly one receipt, so "never answered" does not exist.**
The poster is the only thing that can answer and it answers on every path it
has: the server's reply, the server's refusal, an answer the codec could not
read, a socket that would not open. A send that cannot even reach the poster —
a window with nothing behind its end of the channel — is answered *in the send*.
So there is no timeout, no clock and no expiry sweep in the act path: the
special case dissolved rather than being answered, and the one bound that
remains is `Seat`'s own read timeout, which turns a server that has stopped
answering into a sentence.

**2. In flight is the sentence the click already wrote, with a mark on it.**
The surfaces that read a receipt at all are the four that paint one — the marks
pane, the picker's two writes, the lineage config editor — and each already held
a status line across frames. So the fire writes **what a clean landing means**,
which is known at the click, and the line carries an ellipsis until the receipt
lands: a clean receipt drops the mark and moves nothing else, and anything else
appends the reason. No second phrasing to learn, and no state the reader has to
be taught. Every other act paints nothing new, because none of them ever did:
their durable record is the `ops.jsonl` line the §7.3 banner reads back (INV-2).

**The §3.4 pending echo is neither replaced nor generalized, and that is the
ruling.** bl-adcb found that a migrated read paints the derivation, so the
window's optimism — the echo, the §7.2 live tail — is a fold a seat makes for
itself, and asked whether an act's receipt is what the echo was standing in for.
It is not: they are two facts at two rates. An **echo** stands in for a
*derivation* that has not caught up, and is retired by the world showing the
conversation. A **receipt** stands in for a *server* that has not answered, and
is retired by the answer. They compose — a fire may hold both — and collapsing
them would make a conversation appear on the strength of a gesture having been
*sent*. What does change is the echo's trigger: one held today on a synchronous
`Ok` must be held on the receipt instead, which is the move the fire-and-hold
flows make when they migrate.

**3. `ui.json`: the server writes and the window adopts, which is the ordering
two faces already have.** In process, dispatch took `&mut self.ui` — the
window's own document. Over the wire the server opens the file fresh per
gesture, writes, and the §7.2 worker carries the bytes back as an external
change; `adopt_ui` takes them wholesale unless they hash to what this window
last wrote, which a server's write never does. So an act's own write reads back
as an external change and the window **adopts** it rather than fighting it —
whole-file last-writer-wins is I5, and the window's own writes are write-through
at each set, so the file the server opens already holds them.

What remains is the window's own direct writes (the per-frame §6 ack, panel
sizes) landing between the server's write and the window's adopt, where a
re-save carries the older copy back. That race is **not new** — it is exactly
the one the `gestures/` inbox consumer already has with the frame — and it is
bounded by the derivation cadence. It was untouched by bl-4841's landing — no
act that crossed there wrote `ui.json` at all — so the ordering was stated
rather than discovered, and **bl-1747 paid the check**. The writers turned out
to be three, not four: `MarkSeen` and the two §3.6 deletes. `Prompt` reads the
§3.5 ceiling out of the document and writes nothing, so the file it opens is
one it never dirties. All three cross now, and the residual's own entry records
what the check found: the prune lands whole on the next pass and nothing
fights.

**4. Fire-and-hold is the precedent in structure, and not the mechanism.** The
start claim and the pending echo already hold state across frames awaiting a
derivation, and that is the shape everything converges on — a click that cannot
finish is a fact held until something retires it. But they are not the
mechanism, because what retires them is the world catching up, not an answer
arriving. They survive unchanged; the general handle is the ticket.

**What landed.**

- `src/wire/post.rs` and `src/wire/poster.rs` — the act path's two halves, the
  read path's shape pointed the other way.
- `src/app/acts.rs` — the model's act half: post a gesture, hold what its
  landing re-derives, hand the receipt to whoever kept the ticket.
- `src/shell/act.rs` — the shell's one spelling of an act, `src/shell/wire.rs`'s
  twin: `fire` for the act whose receipt is nothing, `Held` for the act whose
  receipt is a sentence.
- `src/engine/window.rs` — the server's hand-overs to a window, both ends off
  the one loopback seat, split from `server.rs` at DESIGN §12's budget.

**The poster is a thread of its own, and that is a ruling.** An act runs as long
as the verb behind it — a `bl close` runs a project's gate — so posting it on
the asker's thread would stall every standing read for the duration, which is
the frame going blind because the operator clicked something. Acts are
serialized among *themselves*, one connection at a time in the order they were
clicked, which is strictly less blocking than the in-process dispatch it
replaces: there, the **frame** waited. Connection-per-act, like the asker, so
§10's ruling is untouched.

**The `Cli` pair evaporates as a surface migrates**, and it is worth recording
because it is the split becoming visible in the code. A dispatched act needed
`boundary_deps` — the verb binaries *this box* resolved; a posted one carries
the gesture and nothing else, because the server owns the binaries and a seat
never did. Ten click-glue files lost the parameter in this landing and none
gained one. A remote seat could fire every act listed below.

**What crossed in bl-4841**, by the line that decided it then — *an act whose
receipt is nothing, or a sentence, crossed; an act whose receipt gates a
frame-side state change did not*. That line is retired: bl-1747 crossed the
other side of it too, so **everything crosses** and the list below is history
rather than a boundary.

- the §8.2 short verbs — `Stop`, `Scan`, `Nudge` (and `AnswerHold`, until
  bl-42c7);
- the ball verbs — `Close`, `Release`, `Move`, `Assign`;
- the V2 fork cohort — one `Fork` per candidate, in the order composed;
- the four that paint a sentence — `SetMarks`, `PickModel`, `Retarget`,
  `ApplyConfig`.

**The residual, closed (bl-1747): none.** Four were left, and none of them was
more of the same move — each is recorded here with what its receipt turned out
to owe, because the answers are the ruling and the code is only where they live.

- **`Action::Message`.** Its reply gated two frame-side facts in one breath: the
  draft clearing (a refused send leaves the words on screen to be fixed) and the
  §3.4 pending echo. The rendering question — *does a draft stay up for one
  round trip?* — is answered **yes**: it stays until the receipt, and a refusal
  keeps it for good. That is §5.3's own sentence read literally (*a draft is RAM
  until sent*) with "sent" meaning what the server says rather than what the
  click hoped, and it is the only answer that cannot lose typed text. The echo
  moves with it, by ruling 3: same fact, same rate, new trigger.
- **`Prepare` / `Prompt`.** The frame-only aftermath — the §3.4 workspace
  adoption, the held start claim, the §3.3 mint seed a landed fire spends —
  rides the receipt now, and the typed doors the window used to enter through
  are gone from the seat side (the chokepoint still has them; the `Prepare` and
  `Prompt` arms are their one caller). **The seed forced a reframe and got the
  right one.** It was a `Deps` field, which is the server's to fill — but the
  window's greyed §3.3 preview is drawn off it, and a seat that predicts a name
  must be able to fire *that* name. It rides `Action::Prompt` as
  `seed: Option<u64>`: a parameter of the gesture, not of the environment, with
  `None` for a caller that predicted nothing and one default at the one door
  that mints. `Deps::mint_seed` is deleted, and with it the three intakes that
  each spelled the same default. **That default was stamp-derived and is now a
  draw** (bl-d88f, routed from litany bl-8fe8): `Clock::stamp` is unix
  **seconds**, so `content_hash(ts)` had one value per second per box — and
  `litany::mint::mint` is a pure function of one draw and the occupied set,
  which two fires in one second also share (neither has landed a dispatch
  commit when the other reads the living names). Two conversations were minted
  the same name and every seat verb then addressed neither, `ambiguous
  conversation` being the honest and useless answer, whose only escape is a raw
  agent id no start reply carries. The `None` arm draws
  `SplitMix64::from_entropy` — nanos XOR pid, the very path litany's own
  creations take, which is why `litany prompt`/`dispatch` were never affected.
  A seat that predicted a name is untouched: `Some(seed)` still fires the name
  it predicted. **The composer's Enter is two
  acts**, the `Prompt` posted when the `Prepared` lands; that chain is held in
  one place so the draft it composed empties when the *second* one lands, and
  the gesture is judged once exactly as the synchronous pair was.
- **`DeleteWorkspace` / `DeleteAgent`.** The modal holds a ticket beside the
  sentence it already held, disarms while one is outstanding, closes on a clean
  receipt and keeps the reason otherwise. The fire-time re-derivation stays
  fail-closed and unmoved — it is inside the chokepoint, so it now runs where
  every other seat's does. **Answer 3's ordering was checked here and holds.**
  These are the only acts left that write `ui.json` (`Prompt` reads the ceiling
  and writes nothing), so this is where the check was owed: the server opens the
  file fresh and prunes, the window keeps its own copy inside the frame, and the
  §7.2 worker carries the pruned bytes back as an ordinary external change that
  `adopt_ui` takes wholesale — the window's own last write being a different
  document, so the echo test never suppresses it. Nothing fights, and the
  regression naming that is
  `app::tests::deletes::the_engines_prune_reaches_the_window_as_an_ordinary_external_change`.
- **The slash line's act arm.** Same shape as `Message` and answered the same
  way: the typed line clears on a clean receipt and is kept, with the reason
  under it, otherwise. Its **query** arm is untouched — a read is answered in
  place or latched (§9.7), and only the act arm had a receipt to wait for.

**`AppModel::dispatch` is deleted, and the subtraction is the proof.** It was
exactly the size of that list. With it went `AppModel::fire_prompt`,
`prepare_start`, `delete_workspace` and `delete_agent` — the frame's four
private entrances into the chokepoint — and `Deps::mint_seed`. The window's
dialogue is **wire-only in full**, and §1.2 is closed to the letter: the server's
own intakes (the deposit consumer, the listener) are the only callers of
`boundary::dispatch::dispatch` that remain, which is what having one execution
path means. The `Cli` pair went on evaporating as it was always going to
(§9.8's own observation): eleven more click-glue files lost it, and what still
carries it does so for the §8.5 line's *query* arm and nothing else.

**What it unblocks for bl-f297.** That ball's third blocked class — *a read with
nowhere to paint a refusal, or a consumer that reads it synchronously* — put the
§9 config family here, on the grounds that it is answered at click time. It
turns out to need no receipt at all: a click-time read is **a standing question
with a latch**, the click turning it on and the surface declaring it while it
paints, which is the same rule that makes a collapsed pane free. And where such
a read is really a *write's* own re-read — the marks pane's branch — the receipt
already carries it: `Reply::Marks` is the branch re-read after the write, which
is §5.3's receipt discipline (*a receipt is a re-read, never an echo*). One
fewer blocked class.

**The acceptance world answers acts too**, and since bl-1747 it does so for
*every* world rather than the wired ones: the two channel ends are taken at the
fixture's own boot (`shell::acceptance::fixture::world`), because a fixture with
nothing behind its end of the channel is a window whose every gesture is refused.
Two chokepoints — the standing questions through `AppModel::answer`, the posted
acts through `boundary::dispatch::dispatch` over a `ui.json` opened fresh per
gesture — with the transport stood in for and no second dispatch added. A read
that reaches the act queue, or an act that reaches the standing set, is refused
with the sentence saying so rather than quietly answered by the other half.

**A driven frame settles its own acts**, and that is a harness ruling worth
stating. A gesture's aftermath lands on a *later* frame reading the receipt, and
the start family is two acts deep. A window pays that in ask periods; a drive
would have to pay it in counted frames at every call site, which is a fact about
the transport leaking into every test that has nothing to do with it. So
`Screen::run` pays it once — answer what the frame posted, repaint, repeat while
anything was answered — and the loop terminates because only a receipt can post
an act and nothing in the window posts one unprompted. The server's substrate
binaries live on the **world**, not on the driver, for the same reason a posted
act carries no `Cli`: they are the server's, and a seat never had them.

### 9.9 The roster says *when* (bl-b7d9)

**`ConvRow` gained `last_active_unix`** — the conversation subtree's last action
as a **unix epoch second**, on `reply/conversations` beside the `age_secs` that
was already there.

The ask came from the phone's parity ledger, and §12.1's closing sentence is why
it belongs here rather than there: *the wire owes a phone nothing it does not
already owe a laptop.* Every list-shaped seat orders and **stamps** by last
activity. yog answered only the distance, so a seat could sort but could not
say *when* — and the fact was never missing from the server, only from the
spelling. That is §9.4's finding a second time.

Three things were decided and each is the kind that rots quietly if it is not
written down.

- **It is carried, not derived.** A seat holding `age_secs` alone could
  subtract it from its own clock, and then every client says a different time
  for one instant — a phone with a drifting clock, a desktop in another zone,
  a headless `/conversations` piped into a script. The server states the fact
  once and every reader repeats it. This is DESIGN §5.1's own rule reaching the
  wire: the source of truth is `Agent::last_action_unix` (§5.1 #12, bl-cad5 —
  the fold of the tip commit, the newest `messages/` mtime and the live
  streaming tail), gathered at snapshot time, and `nav::convs::row` now spends
  that one gathered value three ways instead of two: it orders the list, it
  ages the row, and it dates it. **Nothing new is stored and nothing is stat-ed
  from the answer path.**
- **Both time fields ride, and they are not two copies of one fact.** The
  obvious subtraction — replace `age_secs` with the stamp — is wrong, and not
  only because withdrawing a field in use is the one §3 change that *does* bump
  the version. `age_secs` is the distance from the **server's** clock at answer
  time, and it is the reply's only carrier of that clock; the stamp is
  absolute. So the pair says strictly more than either half: a seat dates the
  row from the stamp, and a seat that wants the server's `now` — to correct its
  own skew, or to keep a sitting list's ages honest without re-asking — adds
  the two. They cannot disagree, being one value encoded twice at one instant
  in one function, which is the only shape under which two spellings of a fact
  are lawful.
- **Epoch seconds, not RFC3339.** The wire's every other time is an integer of
  seconds — `committed` on the lineage row, `tick_secs`/`lease_secs`/
  `last_act_secs_ago` on the board, the §7.2 staleness stamp, `age_secs` itself
  — and the chokepoint's clock is an `i64` minted at the process boundary
  precisely so every derivation is deterministic under test (§9.7's staleness
  ruling). A calendar string would put a zone and a format into a codec that
  has neither, and would be the second representation this section refuses.

**The corpus moved and `PROTOCOL` did not, by the rule already in force** (§3).
`reply/conversations` gained a field, so its ledger signature moved and its
`since` advanced from 1 to **2** — the standing version, believed unreleased at
the time, so the move was taken as free exactly as bl-3655's follow-lane move
was. `make corpus` adjudicated it rather than an author: at the time, the ledger
refused only a signature that moved while its own `since` **equals** the
protocol being generated — the per-shape test the paragraph below records as
wrong and the one after it replaces. A client vendoring the corpus decodes the
new key or fails its own fixture, which is the whole mechanism.

**That belief was wrong, and §9.10 is where the correction is paid.** `PROTOCOL`
2 shipped in **v0.0.7**, which was tagged before this row landed — so the field
above was added to a shape at a *released* version, and the ledger let it
through only because `reply/conversations` had not yet spent its one move at 2.
The mechanism enforces *one move per shape per version*; the **rule** in §3 is
stricter and is the authority: *any* change to a wire-visible shape — gained
included — bumps the version. Read the two together as: the ledger cannot see
what has shipped, so it catches the second author and not the first. What saves
a client here is that the addition is optional and absent-by-default, so a v2
seat reading a v3 row ignores a key it does not know; what a bump buys is that
it does not have to.

**The test that replaces it: a signature may change only across a bump**
(bl-00de). *One move per shape per version* is recorded above as wrong, and this
is what the ledger enforces instead. The standing record's **top-level
`protocol` is the version it was last generated at** — one field, the whole
term of the test — and `advance` refuses **any** signature change, and any
vanished shape, unless the version being generated is **greater** than that
recorded one. A change that gets through is stamped with the new version. There
is no per-shape reasoning left: `since` is a stamp a client reads, never an
input.

Two things fall out of that, and both are the point.

- **The stamp lands at the bump, not at the first regeneration.** The old test
  let a shape edited at version N take `since: N`; if N was then found spent —
  another ball bumped in the same cycle, or N had shipped — and `PROTOCOL` was
  raised to N+1, the next regeneration saw an unchanged signature, had nothing
  to restamp, and left the record saying the shape moved at a version it did
  not move at. It happened twice in one day: `reply/config` came out at 11 for
  a change that shipped at 13, and `reply/attention` and `reply/acknowledged`
  read 11 on `main` for a move bl-09ef took at 12. Both are corrected in the
  committed record. Under the new test the first regeneration is the refusal,
  so the author bumps *before* anything is stamped and the number cannot be
  stale.
- **A no-op regeneration is still byte-identical**, which is what keeps
  `make corpus` runnable at any moment: unchanged signatures at an unchanged
  version write the same bytes back, and only a *change* needs the version to
  have moved.

What this still cannot see is what has **shipped** — nothing in this tree knows
that — so §9.11's granularity holds unchanged: the ledger's unit is the bump,
not the release, and a second change to one shape inside one unreleased cycle
costs a second integer.

### 9.10 The roster says *why it did not run* (bl-9b88)

**`ConvRow` and the §6 queue row gained `failure`**, the first clause of why a
conversation's latest model call failed, and the `agent` answer gained it beside
the `refused` class it already carried. `PROTOCOL` is **3**.

The server has held the sentence all along and no row carried it. DESIGN §6
holds the derivation and the reasoning; what belongs here is the wire's half:

- **The clause, not the whole.** A row is a glance (§11), so the wire carries
  the provider's `message` — or the adapter's first stderr line — capped, and
  the whole of it stays one query deeper on `/steps`. A seat that wants more
  asks; a seat that only lists is not made to hold a stderr dump per row.
- **Absent, not null, on the conversation row**, the same discipline `pinned`
  and `alignment` already keep there: a reader must never have to tell *no
  failure* from *a failure with nothing to say*. A `bad` tone with no `failure`
  beside it therefore reads as exactly the third thing it is — a call that
  failed and left no words. The queue row spells it `null`, that row's own
  convention (set by `held`, which left the row at major 20).
- **The bump is the rule, not the ledger.** Three shapes gained a field, so §3's
  rule fires; `reply/agent` and `reply/conversations` had also each spent their
  one free move at 2, so the mechanism demanded it independently. Every shape
  whose signature moved now stamps `since: 3`, and the rest stand where they
  were.
- **`tone: "bad"` widened without moving a signature.** It fired for an
  auth-shaped refusal (bl-b43b) and now fires for any failed latest call. A
  seat's action is unchanged — paint the row wrong-coloured — and the spelling
  is unchanged, so this is a widening of when a value is true, not a change to
  what it says. The distinction matters: §3's rule is about shapes and
  spellings, and a value that becomes true in more of the cases it always
  claimed to cover is neither.

### 9.11 The queue says *somebody asked you to look* (bl-6f2f)

**The §6 queue row gained `flag`** — when a flag was raised on the
conversation, and why in the raiser's own words — and `signals` gained the
token `flagged` beside it. `PROTOCOL` is **4**.

DESIGN §6 rule 7 holds the derivation and the reasoning. The wire's half:

- **A new signal token is not a shape change.** `signals` is an array of
  strings and a seat that does not know `flagged` still reads the row; §3 says
  as much of every new spelling in an existing vocabulary. The `flag` object
  beside it *is* a gained field, and that is what bumps the version.
- **`null`, not absent** — one encoder, one convention, and this row's
  convention was set first (by `held`, which left the row at major 20).
- **Two bumps in one unreleased cycle, and that is the ledger's granularity,
  not a second fleet event.** §9.10 raised 3; this raises 4, and neither has
  shipped, so no peer ever spoke 3 and the release carries one number. The
  corpus ledger refuses a signature that moves unless the version being
  generated is greater than the one the record was last generated at (§9.9's
  replacement test, bl-00de), which is *per bump*, not per release — so a
  second change to a shape inside one cycle costs a second integer. That is
  cheap and honest; collapsing it would mean teaching the ledger what has been
  published, which nothing in this tree knows. **Superseded by §9.21's second
  half (bl-9ced):** something in this tree does know now
  (`PROTOCOL_PUBLISHED`), and under bl-bca2's release hold the second integer
  stopped being cheap. A wave of lanes shares one unreleased number.

### 9.12 Which config governs is an answer that moves (bl-e654)

**`reply/governing` lost `branch` and gained `follows` and
`diverged_lineages`, and its `oid` changed meaning.** `PROTOCOL` is **5**.

litany's follow-the-tip ruling (upstream bl-403b, operator 2026-09-01) is
DESIGN §9.4's subject; the wire's half is that one shape now says a different
thing under the same verb, which is exactly §3's bump condition — *what a
spelling already in use is taken to say*.

- **`oid` was the fork commit and is the resolved one.** Before, it named the
  `config/*` ancestor an agent's branch forked off, a commit that never moved.
  Now it names the commit control actually reads at every step boundary: the
  followed lineage's head. A seat that painted the old value as *what this
  conversation runs* would keep painting, and would keep being wrong, which is
  why the number has to move even though the key did not.
- **One enum, two keys, and neither is redundant.** `follows` is the lineage's
  name and `diverged_lineages` is `0`; or `follows` is `null` and the count is
  how many distinct lineage tips reached the conversation and therefore held it
  on its fork commit. The decoder rebuilds the enum off `follows` alone and
  reads the count only where it can be non-zero, so the pair cannot decode to a
  state the encoder could not have written. `null` rather than absent, matching
  what the field it replaced spelled.
- **The count is derived, never scraped.** litany announces the same fact on
  its driver's stderr at every held step (`litany: notice: N diverged config
  lineages reach […]`). yog does not read that line and grows no contract that
  would let it: bl-b95e already deleted the marker table that classified
  litany's sentences and ruled content a diagnosis, never a trigger. Both sides
  run the same git query against the same refs, which is the one place the fact
  lives.

### 9.13 The rows say which tuning a provider takes (bl-23bd)

**`reply/providers` rows gained `effort` and `priority`, two booleans.**
`PROTOCOL` is **6**. The two new ops beside them — `/effort` and `/priority` —
cost nothing: §3's rule is that a new op is a new spelling in an existing
vocabulary and a peer that has not heard of one refuses it in band, by name.
One bump, for the row, and nothing else shape-changing is batched behind it.

DESIGN §9.4 holds the gestures and the reasoning; the wire's half is three
things.

- **The vocabulary is the operator's, and the dialect's stays in the adapter.**
  The wire says `effort` and `priority` because that is what the *config* says
  and what a person means. `reasoning_effort`, `thinking.budget_tokens`,
  `service_tier`, `flex` and `batch` are provider spellings; they do not appear
  in an envelope, a reply, a help page or a refusal, and the day a cost-saving
  lane is wanted it widens `priority`'s type rather than leaking one dialect's
  word upward. This is litany's own rule at ARCH §4.3, kept at the wire because
  a boundary that spoke one dialect's vocabulary would make every other dialect
  a translation.
- **A capability is a column of the row it is about.** The two booleans ride the
  provider row rather than a query of their own, for the reason bl-7407 already
  refused a second answer about the same subject: a seat would have to join it
  back, and a capability is a fact about a row exactly as its credential model
  is. They are read as columns out of `bz --list-providers --json` (brazen
  0.0.7, upstream bl-50a5) and re-derived nowhere — which is strictly better
  than the match on `ProtocolId` yog would otherwise have written, because
  brazen folds the dialect's own declaration together with **that row's**
  `unsupported_body_keys` decline, and only the row can see the second.
- **They gate a control, never a write.** A row that takes neither knob hides
  both selectors; it does not refuse the gesture. The config field is always
  lawful — a level a model declines is the provider's own refusal, arriving in
  the step's failure where it can be read — and a boundary that refused here
  would be refusing on the strength of a question that went unanswered. Absent
  is `false` at the column read and the booleans are **required** on the wire:
  an unanswered question may not block a row, and it may not grant it a control
  either, so the seat is told outright rather than left to infer.

### 9.14 What a workspace's roles are set to (bl-2410)

**A new read, `roles`, answering the focused workspace's role assignments** —
provider row, model id, effort level, priority lane, one row per role. It joins
the §9 config family as its sixth member (bl-719a folded that family onto one
carrier), so it is a member of an existing subject rather than a new one.

**It is an addition, and `PROTOCOL` therefore stays where bl-23bd left it** —
§9.8's reason verbatim: strict decode already refuses an unknown op in band by
name, and the drift ledger records both new shapes at the standing version. The
ledger is the authority on that and it was asked: `reply/roles` and
`request/roles` entered at the standing version, and no existing signature
moved. A bump was considered and rejected, because a bump is not free — every
client re-vendors — and there was nothing to batch it with: nothing else
shape-changing stood unshipped on `main`, and this change moves no shape.

**The ruling it answers** (operator, 2026-09-01, reversing the tuning design's
stays-out decision): a control should open showing what the workspace is
actually set to, not blank until this device sets something. The server holds
that truth and no seat could ask for it.

- **`providers` was the wrong shape, and the reason is the subject.** That
  answer is per *provider row* — brazen's table, scoped to a workspace, saying what
  each row is **capable** of, `effort`/`priority` included since bl-23bd. This
  one is per *role* — the workspace's own config, saying what has been
  **chosen**. Capability and choice are different questions with different
  cardinalities, and no projection of the first contains the second. Widening
  the rows would have made one answer carry two subjects joined by nothing.
- **`config` was the wrong shape for the opposite reason.** A seat can already
  read `providers.yaml` as raw text through the §9 read, and a seat that parsed
  it would be the second reader of an anchored block grammar litany's own
  parser is private for — REMOTE §9's whole shape is that the seat holds no
  derivations. One grammar, one reader, and the wire carries the rows.
- **It is read where the write lands**: the tip of the lineage §9.3 writes,
  which is the commit `/model`, `/effort` and `/priority` stage against and —
  under follow-the-tip (§9.12) — the one every conversation there resolves at
  its next step. So a seat that just wrote reads its own write back, and what
  it reads is what governs rather than what governed.
- **`effort` is the file's own word, `priority` is a boolean, and the asymmetry
  is deliberate.** The *gesture* asserts a level from a closed set; this
  **reports** what the file holds, and yog does not own that file — the §9.1 raw
  editor is the operator's authority. Flattening an unrecognized level to
  absent would say *nothing is set*, which is the exact defect this read exists
  to end, so the word rides across and a control can show that it does not
  recognize it. `priority` has no such case: `false` and omitted are one fact
  upstream, so there is nothing a stray word could mean but *not asking*.
- **A role on a registered machine's row says so** (bl-471d, edition 30;
  §5.7): `client` and `row` beside `provider`, absent together for a role on
  the server's own row. `provider` stays the whole name and the one thing a
  seat sends back.
- **Nothing set is an answer, not a refusal.** A workspace whose config cannot
  be read, or whose `roles:` block is absent or inline, answers the empty list.
  That is the opposite of the §11 `governing` read, which refuses — and the
  difference is real: *this conversation has no policy* is never true, while
  *this workspace has assigned no role* is a state every fresh world is in.

### 9.15 The roster says who owes this op a control (bl-8758)

**Every `reply/help` row gained `surface`, one word: `control` or `machine`.**
`PROTOCOL` is **7**. It is the interface-parity contract's single new fact
(`docs/PARITY.md` §2) — `control` means every seat-class client owes that op a
discoverable interactable, `machine` that it is spoken by programs and owed by
nobody. Sixty-one of the sixty-six rows are `control`; the five that are not are
the routing leg's own ends.

- **It rides `reply/help` because that is the artifact clients already vendor.**
  A parity gate reads its roster out of `corpus/reply/help.json`, replays it
  against its own walked inventory of `act:<op>` tags, and never reads another
  client's tree — which is what makes the ledger one fact with one home rather
  than a pairwise diff that goes quadratic at the third surface. A second file
  beside the corpus would have been a second list to keep true, and §3 already
  refuses those.
- **The unit is the op token, never the `Action` variant.** yog folds families
  (`Ball`, `Monitor`, `Fan`, `Route`, `Tune`) to one variant over a family verb
  and the wire spells each member as its own `op`; a control fires an op, so a
  folded family is classed per member. `HelpRow::verb` is that token, and it is
  already the envelope's `op` and the corpus filename.
- **The bump is the rule, not the ledger** — §9.9's correction, applied. Help's
  signature last moved at **1**, so the mechanism's one-move-per-shape-per-
  version test would have passed a change at 6 in silence. §3's rule is
  stricter and is the authority: a field *gained* on a wire-visible shape bumps
  the version. Here the bump is also the point rather than a tax, because the
  classification only reaches a client through a re-vendor and a bump is what
  compels one. §9.14's `roles` rides it: that read declined a bump of its own
  for want of anything to batch it with, and this is the thing to batch it
  with — the re-vendor it did not want to force happens once, for both, inside
  the same unreleased cycle.
- **`offer` and its three siblings carry a class like every other op**, being
  ordinary help rows (an operator act at a seat, so `control`). What carries no
  class is yog's **argv** surface — `yog env`, `yog bl`, `yog exec` and the
  rest are process-level words crossing no §8.5 boundary, so no seat can owe
  one a control; they share the row type for its text and never reach this
  reply.

### 9.16 The transcript says the conversation is dead (bl-015b)

**`reply/transcript` gained a row kind, `wounded`, and `reply/steps` lost
`auth_failed`.** `PROTOCOL` is **9**.

A conversation refused at its first model call answered one committed entry and
no tail: the pane a seat paints from it was honest and useless, and the remedy
— sign a provider row in — was named on no surface the operator was reading.
yog held the fact the whole time (§9.10's `failure`, the roster's hue, the
per-step `auth_row`); what it lacked was a seat for it where the reading
happens. DESIGN §6 and §8.5 hold the derivation and the ruling; the wire's half
is this:

- **The notice is the WOUND, not the refusal.** A refusal, a driver that
  produced nothing and an output limit that ended the turn are one sighting to
  an operator — *this conversation is not coming back* — so the row carries
  yog's §7.3 wound vocabulary whole and the refusal is one arm of it. A
  refusal-only row would have been a second answer to a question the server
  already answers four ways.
- **It is a virtual trailing entry, and the third of them.** `compacted` stands
  in a hole the compactor left and `streaming` rides the open response; this
  rides the steps tree. No file backs any of the three, and a seat needs no new
  rule to render one — the shape is a `rows[]` entry like the rest.
- **The class token crosses; the sentence does not.** `wound` is the class
  (`no_response` / `output_limit` / `refused` / `none`), `wound_reason` the
  adapter's own words when the no-response class left any, `auth_row` the
  provider row a refusal routed to. The banner a seat paints is a projection of
  those three, and a headless seat runs the same projection — the rule
  `compacted` already states for its counters, on a third shape.
- **`no_response` covers a step that failed in band, and that took no bump**
  (bl-6816). A step whose every attempt ended on an `error` event — a DNS
  failure three times over — and that never settled is a conversation that
  got no answer, which is the class's meaning; its `wound_reason` is that
  event's `message`, the words the agent row's `failure` already carried.
  No key, token or shape moved: a value the wire already allowed now also
  arrives for a second on-disk shape, so `PROTOCOL` stays where it was.
- **The steps row spells the same three keys, and one fewer than it did.**
  `auth_failed` was the §8.3 affordance as a boolean beside `auth_row`, and
  `refused` now says exactly what it said. One encoder writes the wound on both
  shapes, so the two cannot drift into two dialects of one enum, and a seat that
  read `auth_failed` reads `wound == "refused"` instead.
- **The bump is the rule, not the ledger** — §9.9's correction again. Both
  shapes' signatures last moved below 9, so the mechanism's
  one-move-per-shape-per-version test would have passed a gain and a loss in
  silence. §3's rule is the authority: a field gained, and a field lost, each
  bump the version on their own.

### 9.17 The trail says what it stands at (bl-4d81)

**`reply/ops` gained three fields — `failed`, `exit_label` and `standing`.**
`PROTOCOL` is **11**.

DESIGN §7.3 rules that a failed action is *"an answered fact, never
stderr-only, and said exactly once"*, at the one surface the op's `origin`
names, and that its alarm ends two ways — retirement by a newer clean run of
the same verb, or the operator's ack watermark. Every one of those was a
derivation the server owned and none of them crossed: the reply handed out the
durable `ops.jsonl` line and nothing else.

- **The classification crosses, not a second query.** A seat that wanted the
  banner had to re-implement the sentinel table (`-1`/`-2`/`-3`/`-4`), the
  `128 + n` signal reading, the `(cwd, verb)` retirement key, the ack scan and
  the origin grouping — five derivations this document names one home for
  apiece, and whose failure mode is a seat quietly disagreeing rather than
  failing to build. `Query::Failures` was the other candidate and is refused:
  it answers a *selection* over the same rows, so it would be a second reading
  of one trail with its own staleness, and the rows would still have to say
  what they were for the pane beside the banner.
- **One field for both endings.** `standing` is `clean` / `detached` / `live` /
  `retired` / `acked` — DESIGN §6's outcome folded with §4.2's watermark. A
  banner is *the rows standing `live`, grouped by `origin`*, which is §7.3's
  "one banner per subject" with no derivation left in it; and a seat can say
  **why** an alarm is down, because retirement and the ack are told apart.
- **Total, never absent.** The vocabulary covers a clean row and a handoff as
  well as the three failure standings. The alternative — the field present only
  on failures — would leave a reader telling *ran clean* from *handed off, no
  exit observed* by re-reading the `exit` integer, which is the very thing the
  row exists to stop.
- **`failed` rides beside it deliberately.** It is the row's **own** question,
  answerable of a single line held alone — an expanded detail, a banner
  quoting one row — while `standing` is a fact about that row's place in a
  tail. The corpus round trip decodes only `standing`, because the other two
  are recomputable from the line and the encoder recomputes them: the wire
  states a derivation so a seat need not do it, and no second authority for it
  is created (`conv_row`'s `display` is decoded on the same rule).
- **`origin` did not move and did not need to.** It is stored on the line
  because it cannot be derived (bl-48f8), it already crossed, and it is what a
  banner groups by. What changed is only the reading.

**What a client owes this bump:** re-vendor `corpus/`, whose `reply/ops`
fixture now spells one trail carrying all five standings, both `failed`
answers and three readings of `exit_label`. A client that renders the trail
should stop classifying `exit` and read the words; one that does not render it
still decodes the fixture, which is what catches the fields it drops.

### 9.18 A config file is answered as the typed thing it is (bl-dc3f)

**`reply/config` gained `settings`.** `PROTOCOL` is **13** — not a batch onto
bl-09ef's 12, which landed on `main` ahead of this: whether a release captured
it first is a race no reader could resolve afterwards, and §9.15's batching is
an exception rather than the rule.

DESIGN §9.5 rules that *"every setting the files declare is answered as the
typed thing it is"*, judged at input rather than at Apply. yog holds that
enumeration — a schema per file, a control per field, the bounds the control is
legal in, and the provider judgement the §9.4 pick gate makes — and answered
none of it: `ReadConfig` returned bytes, so a seat editing `cadence.yaml` had
exactly the blind buffer the ruling was written to end.

- **One answer, both views, one read of disk.** The reply now carries the
  destination's `text` and, beside it, that file's schema applied to *those very
  bytes* — never a second read, which could be of a different state. The
  alternative was `Query::ConfigSchema`, a pure interface-description read like
  `Query::Help`; it is refused because a schema alone does not say what the
  values ARE, so a seat would always have to join it against a `ReadConfig`, and
  two reads of one file have staleness between them.
- **A flat list, each row naming its `entry`.** `models.yaml` declares one entry
  per model id and `providers.yaml` one per role, so the rows group — but a
  grouping is `entry` read twice, and a seat makes it while it paints. The
  server keeps no second shape for it.
- **The bounds ride the control**, as a shape rather than four optional
  siblings: `{"kind":"number","min":…,"max":…}` beside the bare
  `{"kind":"provider"}` / `list` / `text`. Judging at input is the ruling's own
  verb and cannot be done without the range, and yog's ranges are the worker's
  own consts — a seat re-deriving them would be a second authority on the
  clock's limits.
- **`fault` is absent, never null.** It is the row's judgement in words, and the
  provider arm is literally `grammar::is_unknown_row` — the same call §9.4's
  pick gate makes — so the typed view and the gate cannot disagree *across* the
  boundary and not merely inside one process. An unanswerable brazen is an empty
  table, which faults nothing: no surface may refuse on the strength of a
  question that went unanswered.
- **A file with no schema answers an EMPTY array**, not an absent key. §9.5's
  three justified raw-text fallbacks — brazen's `config.toml`, a
  `workflows/*.yaml`, a config commit's prose paths — are the general path with
  empty input rather than a branch, and a seat with no settings is already
  showing the raw editor.
- **The write is unchanged.** `ApplyConfig` still carries the whole text through
  the same stage → gate → hash-guard → rename pipeline; a typed edit is a seat
  composing that text and applying it, which is the act the raw editor already
  makes. No new act, no per-setting write, no second commit per keystroke.

**The bump is the rule, not the ledger** — §9.15's correction, applied again.
`reply/config`'s signature had stood at 1, so the mechanism's one free move per
shape would have passed this in silence; §3's rule is the authority, and a field
gained on a shape already in use bumps the version. **What a client owes it:**
re-vendor `corpus/`, whose `reply/config` fixture now spells three frames — a
file with no grammar, a `providers.yaml` whose role is bound to a row brazen's
table does not carry, and `cadence.yaml`'s three bounded numbers — so every
control kind and both `fault` readings cross.

### 9.19 The `prompt` door says *sign in first* (bl-2291)

**No shape moved and `PROTOCOL` stands at 13.** What widened is *when* a
`prompt` act is refused: DESIGN §8.1's bl-1fd0 rung — in a workspace holding no
usable provider credential, the first thing to say is sign in — now lives at
the server's `Prompt` door, in the order blank goal → sign in → confinement →
ceiling. The refusal rides the `{"ok": false, "error": …}` every act already
answers with, so this is §9.10's own distinction applied again: a value that
becomes true in more of the cases it always claimed to cover is neither a
shape nor a spelling, and a seat's action is unchanged — paint the refusal
where every refusal is painted, and keep the goal, because a refused fire
spends nothing.

**Why the server and not the seat.** §8.1 had left the fold to whichever seat
asked `/providers` first, and none did: a seat re-judging the rows is a second
implementation of a settled decision, and there are two seats. The server
holds the workspace, so the server judges it, once, at the one door a click, a line
and a deposit all pass. **What a seat owes it:** nothing new on the wire. A
seat that holds a start across the two acts retires it on the refusal and
hands the goal back to the box — the seat repository's bl-b180 records that
half, including the one thing this side cannot tell it: which act a refusal
frame answered is a fact the seat's own poster holds, since a refusal carries
no `kind`.

**A role naming `<row>@<client>` passes on the qualification** (§5.7,
bl-7467): the wall neither declares that row nor holds its credential, so
the door asks only what is durable — the machine is registered in this
workspace and advertises `bz` — and the call itself says, in band, what was
missing.

**What it does not carry, on purpose.** No `sign_in_required` field on the
`prepared` body and no standing *ready?* query: the first would make a seat
hold a prediction the door re-derives anyway, and the second is a read a
start typed before its answer must race — the question dissolves at a door
and would only be answered at a query.

### 9.20 The trail says who said it (bl-e59e)

**`reply/ops` rows gained `client`** — the identity that made the act: a
connection's certificate common name, or `local` for the window, the
`gestures/` inbox, `yog gesture` and yog's own loops. `PROTOCOL` is **16**.

This is round-1 ruling 5 (*identity is the leaf*) landing on the durable half.
§4.1 already makes the leaf's common name the identity, §4 narrows the whole
published derivation by it and §5's roster renders it — and then the server
dropped it at the one place a person later has to reconstruct what happened.
Two seats depositing into one conversation within the same second left two
rows spelling `argv`, `cwd`, `origin` and `exit` and nothing that told them
apart. **It is the one fact here that cannot be recovered later**: presence is
a point-in-time observation by design, so nothing after the fact can say who a
row belonged to.

- **It is a field of the row, not of the connection.** The identity changes at
  the rate of the *act*, which is why it is written durably where presence (§5)
  is deliberately not. That distinction is the whole reason the two facts can
  live at different rates without disagreeing.
- **The vocabulary already existed.** `local` is §3's reserved in-world
  identity, so a row yog wrote about itself has a true answer rather than a
  blank, and the type on the wire is the registry's own — a trail row and a
  roster row spell one identity one way.
- **The deposit's own frontmatter is litany's half and is not claimed here.**
  A delivered message still reads `from: user`, because `from` is the *sender
  role* litany's ARCH §2.11 defines (an agent id, or the reserved `user`) and
  the compaction sweep and the reply-address derivation both key on it. Which
  *seat* spoke is a third fact, and it belongs beside `from` rather than
  instead of it; that is an upstream ball, and until it lands the trail is
  where a shared workspace answers who said what.
- **A field gained on a shape already in use**, which §3's rule bumps outright.
  The ledger would have caught this one too — `reply/ops`' signature last moved
  at 11 — but the rule is the authority and is stricter than the mechanism.

### 9.21 A conversation can be born on a role (bl-9ced)

**`reply/prepare`'s `prepared` body gains `role`**, and every shape that
carries a `prepared` gains it with them (`request/prompt`, `request/fan`,
`reply/fanned`, `reply/prepared`). A field gained on a shape already in use,
which §3's rule bumps outright — **and it lands on 18, the version bl-58bb
raised, rather than on 19.** That is the sharing the version's own ledger entry
asked for, and §9.11's amendment below is what made it possible; the wire is
otherwise untouched.

- **What it carries.** The role the conversation is born on: the
  `souls/<role>.md`, the `providers.yaml` assignment and the `tools:` grant
  litany resolves out of the **same** config commit `lineage` already chose
  (litany 0.0.12, upstream bl-946c). `null` — a real value of the field, as
  `binding`'s and `lineage`'s are — is litany's `worker`, so a body that names
  no role is byte-identical in meaning to every body yog answered before this.
- **yog derives nothing into it, and that is the point.** A lineage falls out
  of the ball's tags (§8.7); a role does not fall out of anything. Which role
  an operator wants their **own** conversation under is a choice made between
  the prepare and the fire, and plan mode is exactly that choice — so `prepare`
  answers `null` and the seat deposits the body back as `/prompt` with
  `"role": "planner"`. A prepare reply is the next gesture (§8), so this is one
  field of a body the seat was already carrying verbatim: no second op, no
  second round trip, no state on the server between them.
- **A bad value costs a decline, not a half-born conversation.** litany
  resolves the role *before* the fork, so a role the governing commit does not
  declare — or declares with no soul — leaves no branch, no ref and no
  worktree. yog holds no second validity check that could disagree with it.
- **What did not move: `/retarget`.** litany 0.0.12 also takes `--role` on the
  retarget landing, which is how a running conversation changes role and how a
  finished plan is accepted (`--role worker` back on the same lineage). yog's
  `/retarget` is still the bare verb (§9.4) and carries no role, so accepting a
  plan is not yet one gesture here. Naming it rather than shipping it: the
  start is where plan mode is *entered*, which is the half the seat asked for,
  and the return half is a second field on a second shape that would want its
  own beat and its own ledger line.

### 9.11 amended: the ledger refuses against the PUBLISHED floor (bl-9ced)

**Superseded in turn by §3.2 (bl-e598)**: a gain no longer consults the floor
at all — it is stamped an edition and bumps nothing — and the floor licenses
only a removal or a re-type, beside a deprecation. The residual named below
stands, read far more rarely.

§9.11 ruled that two bumps in one unreleased cycle is the corpus ledger's
granularity, and gave the reason: *"collapsing it would mean teaching the
ledger what has been published, which nothing in this tree knows."* Both halves
have since changed.

- **Something does know.** `src/wire/hello/version.rs` now states
  `PROTOCOL_PUBLISHED` beside `PROTOCOL` — the left-hand side of the `<n> → <m>`
  heading every ledger entry already wrote in prose, written once where a
  program can read it. The corpus ledger's rule refuses a shape that moved at
  or below **that** floor instead of at or below the version the record was
  last *generated* at, which was only ever a proxy for it. A wave of lanes
  therefore shares one unreleased number, which is what bl-58bb's entry
  instructed and what nothing could honour until now.
- **An extra integer stopped being cheap.** Under bl-bca2's release gate
  (§3) a raise HOLDS the release until `thrall`, `lernie` and `yog-android`
  carry the number on their mains. A wave that costs three numbers costs nine
  consumer edits and three windows in which no published suite composes, and
  that is the cost §9.11 was weighing against a single integer when it had no
  such gate to weigh.
- **The residual, stated.** `PROTOCOL_PUBLISHED` is a stated fact, not a
  derived one. The derivation exists —
  `scripts/protocol-gate.sh read` over yog's newest `v<x.y.z>` tag is what
  `.github/workflows/release-automerge.yml` already does — but it needs git and
  a network, and the ledger's gate is an ordinary unit test that must run on a
  bare checkout. So a lane that raises `PROTOCOL` after a release and forgets
  to raise the floor with it is under-strict for one wave. That is strictly
  better than the standing state, where the answer to every shared wave was
  *take another integer*, and the pair is read together in one file so the
  forgetting is visible where the raise is made.

### 9.22 The learning loop is reachable (bl-dd88)

**Two new ops and one new reply kind, and `PROTOCOL` does not move** — §3's
rule, applied: a new `Query`, a new `Action` and a new reply kind are all
refused in band by name if a peer has not heard of them, which is the boundary
correcting itself rather than two protocols meeting. What clients owe is a
corpus re-vendor to gain the shapes, not a re-pin to keep the ones they have.

litany's reviewer stages a config patch on `proposal/<reviewer-id>` and the
learning loop's whole design turns on a person being able to read it and veto
it. Nothing on this wire could: `lineages` enumerates `config/*` only, and
`governing` answers the commit a conversation resolves, never a candidate. So
the veto lived at `litany proposal` on the server's own box — an `ssh` and a
container `exec` on a server install, which is the thing this boundary exists to
make unnecessary.

- **`request/proposals`** — `{"op": "proposals", "workspace": "…"}`, with an
  optional `"id"`. The listing, and — when `id` names one — that proposal
  **whole** beside it. One op at two depths, `files`' own shape: a seat that
  names an id has already been answered the row it names, so a second ask would
  be a second derivation of one subject. The id is **absent** rather than null
  for the bare listing, because absence is the fact.
- **`reply/proposals`** — `rows` plus an optional `whole`. A row is
  `{id, lineages, parent, fresh, diffstat, subject}`. **`fresh` crosses even
  though a seat could infer it from an empty `lineages`**: that inference is a
  rule, and the wire states a derivation so a seat need not own one (§9.4) —
  only the server can be sure the two were read in one pass, which is what makes
  the pair honest. `whole` is absent, never null, for the bare listing.
- **`request/proposal`** — `{"op": "proposal", "workspace": "…", "id": "…",
  "verdict": "accept"|"reject"}`. The settle. **Both the id and the verdict are
  required**: a settle that took "the only one" would do something different the
  day a second proposal was staged, and a verdict that defaulted would make the
  destructive half the easy one. The verdict is a **word** and not a boolean —
  accept and reject are two acts, not two values of one — and it is read back
  strictly, the closed-vocabulary discipline `effort` already takes. Its answer
  is the ordinary `reply/outcome` every §8.2 verb earns, because the act is a
  workspace-bound `litany proposal`: the compare-and-swap that fast-forwards a
  lineage stays in the one place that owns it, and a stale proposal, an
  ambiguous one and an unknown id come back in litany's own words, naming the
  tip, the lineages and the pool respectively.

Both ops are members of the §9 config family — a proposal is a candidate config
commit, which is the same subject `lineages` browses and `config` writes. yog
DESIGN §9.6 carries the rest: why the read is derived server-side and the settle
is not, and why freshness is read at ask time and stored nowhere.

### 9.23 The wire says what it cost, and takes the rate (bl-d13d)

**The rule DESIGN §3.5 states — a token count never travels without the cost
the table puts on it — is a wire rule, and this is where it is paid.** Four
shapes already in use gain a field, and **one edition carries all four**
(§3.2, bl-e598): an addition is stamped by `make corpus` in
`corpus/shapes.json` and moves no major, so `PROTOCOL` stays where it is and
a seat that vendors the ledger reads the four new keys as optional past the
floor. (The ruling was written against the exact era and said *"one bump
carries all four: `PROTOCOL` is 17"*; bl-53d1 landed it under the edition
rule instead, at edition 19, and nothing about the shapes changed.)

- **`reply/steps` rows gain `cost`**, that step's own bill priced by that
  step's own `(provider, model)`.
- **`reply/science` attempts gain `cost`** beside `usage`.
- **`reply/rail` notches gain `cost`** beside `budget` — the same rollup the
  notch's token figure already is, priced.
- **`reply/workspaces` rows gain `spend`** — the workspace's whole priced
  figure, which is the per-workspace ledger lernie bl-9bae found missing and
  the same `spend::priced` filter over `Snapshot::bills` the board runs.

The shape is the one the board's ball rows, `reply/workspace-balls` and
`reply/agent` already carry and lernie already decodes (`reply/spend`):
`{"micro_usd": <u64>, "usd": "<server-rendered>", "unpriced_tokens": <u64>}`,
the key **absent** — never zero — when the price table is empty. Derived text
rides beside the fact, as §9.7 ruled: a seat paints `usd` verbatim and never
multiplies, because the box that holds the rates is the only box that may
say the number. A `$0.00` is a priced figure (a subscription row); an absent
`cost` is an unpriced one; `unpriced_tokens` above zero makes the figure a
floor, and a seat says *at least*. No attribution clause on these four: each
is its own scope.

**One read and two acts, all new shapes — additions under §3.2 like the four
fields above, stamped at the same edition.**

- **`Query::Prices` → `reply/prices`**: `{"kind": "prices", "rows": [{"provider",
  "model", "input", "output", "cache_read", "cache_write"}], "ceiling": <usd>,
  "spent": <cost>}`. `rows` is the table flattened, a `"*"` model carried as
  the literal string; rates are the operator's quoted USD-per-million
  decimals, read back exactly as written; `ceiling` and `spent` are absent
  keys when there is no number and no priced spend respectively. It addresses
  no workspace — the table and the bound are world facts (DESIGN §4.1, §3.5
  bl-a80a) — so it stands beside `workspaces` and `clients` in the
  window-level set (lernie DESIGN §4.21) rather than under a workspace. Slash form
  `/prices`.
- **`Action::Price { provider, model, rates: Option<{input, output,
  cache_read, cache_write}> }`** — `/price <provider> <model> <input> <output>
  [<cache_read> [<cache_write>]]` writes the row (an omitted rate is zero, the
  table's own default), `/price <provider> <model> off` deletes it. The
  receipt is the re-derived `prices` reply.
- **`Action::Ceiling { usd: Option<f64> }`** — `/ceiling <usd>` and
  `/ceiling off`. The receipt is the same `prices` reply. The act releases
  nothing (bl-42c7): the ceiling refuses in band and parks no call, so the
  `released` count the reply carried from edition 19 is retired at edition
  33 and a moved number binds at the next consult.
  A refusal — a negative number, an unparseable rate, an unknown provider row
  (the workspace's `providers` answer is the roster the seat validates against,
  and the server refuses in band naming it) — rides the `{"ok": false,
  "error": …}` every act already has.

**What did not move.** The birth refusal's sentence and its `yog-step
ceiling` trail row (§9.8); `reply/board`'s `ceiling` verdict, still the same
`Ceiling::verdict` text; the figure's encoder, still one function. And the §6
table is unchanged: `ui.json` still holds exactly `seen`, `pinned`,
`ceiling`, `prices` — the door reaches two keys that were always there.

**Why this ruling is numbered after the two that landed after it.** It landed
the same evening as §9.20 and both took that number. By the time the collision
was found, lernie's and yog-android's own `docs/DESIGN.md` cited §9.20, §9.21
and §9.22 by number — a section number is an ADDRESS other repositories hold,
and there are four of them (§12). So the duplicate resolves by giving this one
the next free number rather than by shifting two sections that are already
cited from three other trees. The chronology is in the `PROTOCOL` numbers this
ruling and its neighbours state (16, **17**, 18) and in the ball ids, which is
where it was always readable. `tests/design_citations.rs` holds the gate that
keeps a second collision from landing.
### 9.24 The workflow mark is reachable (bl-b680)

**Two new ops, one field gained on a reply in use, and `PROTOCOL` does not
move** — §3.2 applied: the field is stamped edition 19 in `corpus/shapes.json`,
the ops are new spellings a peer that has not heard of them refuses in band by
name, and a seat re-vendors the corpus to gain them rather than re-pinning to
keep what it has.

litany 0.0.13 (upstream bl-5c02, ARCH §6 *The workflow mark*) made `litany
workflow <ws> <agent>` a READ — which `workflow.yaml` governs this agent, and
whether a mark on it, a mark on an ancestor, or the followed lineage answered —
and the same verb with `--config <lineage>` the write of the standing ref
`refs/litany/workflow/<agent>`, `--clear` its deletion. None of it could be
asked or done from a seat: the boundary reached `workflows/<name>.yaml` as a
config *destination* and spoke no workflow op at all. The android
workflow-selector (yog-android bl-feee) was filed against that gap.

**Three asks, and two of them dissolve into frames that already exist.**

- **What a conversation can be marked to is `request/lineages`.** A mark
  names a config lineage's head — litany's preflight is `require_lineage` and
  a parse of that head's `version` and `workflow.yaml` — never a file. The
  harness `workflows/` directory the ball named is litany's *template pool*
  (`install.rs`, what `litany new` freezes into a fresh config), which no mark
  can name; the browse a selector needs is the lineage listing this wire has
  had since §9.7, each lineage with the files its tip holds. No new read.
- **Which workflow governs now rides `reply/governing`**, grown
  `workflow_mark`: `null` on the general path — the followed tip's
  `workflow.yaml` governs — else `{holder, oid, short_oid, lineage}`. `holder`
  is the descent id carrying the mark, the agent's own or the ancestor whose
  mark it inherits (marking a root switches its whole tree, and the agent
  asked about need not be the one wearing it); `oid` is the marked commit;
  `lineage` is the `config/*` name standing exactly on that commit, or `null`
  once the lineage has advanced past a mark that pins an older one — rendered
  as the absence it is, never declined. **Beside the commit, not instead of
  it**: a mark moves `workflow.yaml` alone, the models, souls and manifest keep
  following the tip, so `oid`/`follows`/`files` still describe the tip and
  this field names the one file that comes from elsewhere. `null` rather than
  absent, matching `follows`' own spelling of its absence; a reader that never
  heard of the key reads the answer it always did. It is read live off the
  agent's descent whatever `at` named, because a mark is standing state now
  and not a fact of the commit a pin selects. **Derived, never scraped**: yog
  walks the same refs litany's `nearest_mark` walks
  (`config_edit::branch::workflow_mark`, on `follow.rs`'s port of
  `current_config`) and does not read the verb's one-line stdout back —
  bl-b95e's ruling that content is diagnosis and never a trigger, and §9.12's
  same reasoning for the held count.
- **The act is new: `request/workflow` and `request/clear-workflow`**, one
  `Action::Workflow { workspace, agent, config }` with two ops on the
  pin/unpin precedent — the op token IS the direction, so a clear can never
  read as a set that lost its field, and the set's `config` is required
  because choosing among lineages is the act's whole point. `/workflow
  <lineage>` and `/clear-workflow` on the line, the conversation the seat's
  exactly as `/retarget`'s is. The executor is the workspace-bound `litany
  workflow <ws> <agent> --config <name>` or `--clear`, piped, answered as the
  ordinary `reply/outcome`: an unknown lineage, a head whose `version` or
  `workflow.yaml` will not parse, and an agent the workspace has not got each
  come back in litany's own words, and every one of them precedes the write.
  An unknown workspace or conversation refuses at the chokepoint's one
  resolution before anything runs, as every conversation act does (§8).

It is not a `Retarget` with a name: a retarget moves the whole config by
re-forking the branch, this writes one standing ref and touches no branch. And
the read is not a verb, because the fact already had a home — the governing
answer is *which config governs*, and the mark is that question's second half.
DESIGN §9.4 and §8.2's verb table carry the server's side.

### 9.25 A remedy is named by the seat's verb (bl-7ada)

**No shape moved and `PROTOCOL` stands.** What is ruled is the words inside
the `error` strings and notes every answer already carries: **a server
sentence that names the operator's next move names it as a slash verb — never
as a pane, an editor, a file or a key to open by hand.** The seats turn a
`/word` in a server sentence into a door (the seat repository's bl-7a77), so
`/login <row>`, `/model <role> <provider> <model-id>`, `/config brazen`,
`/config cadence` and the bare `/config` are remedies an operator can click,
while *"use the Config editors"* named a door no seat could open and no wire
read could find. A file or a key may still be named as **what** to change —
*raise the role's `max_output_tokens` with /config* — but never as **the way
in**. Where the exact destination is spelled by `/config`'s own words
(`brazen`, `cadence`, `models`), the sentence spells it; a lineage file, whose
destination needs a lineage and a path the sentence does not know, gets the
bare verb, which opens the pane on the two dropdowns that choose them.

**What it does not cover.** An act no seat verb performs — removing a leaf the
mint could not shred on the server's own disk, carrying a certificate to
another box — still says *by hand*, because naming a verb that does not do the
act would be a door onto the wrong room.

### 9.26 The held row said which scopes an answer may take (bl-0da6) — removed

**Removed** (bl-42c7). The §6 queue row's `held` object gained `scopes` at
edition 23, on `reply/attention` and `reply/acknowledged`: the scope words an
answer to that park could take. Nothing parks and nothing is answered, so
`scopes` is retired at edition 33 and the `held` object it sat inside is
removed at major 20 (§3.2's migration note). The section number is kept so
later sections keep theirs.

### 9.27 The sign-in catalog is its own read (bl-c6e3)

**A new read, `catalog`, answering the workspace's sign-in catalog** — every
provider row `bz --login` can serve, signed in or not — in **exactly**
`reply/providers`' row shape under its own kind. An addition: `PROTOCOL`
stands at 19 and the corpus ledger stamps the two new shapes at the next
edition; no existing signature moves.

    {"op": "catalog", "workspace": "ws"}
    {"kind": "catalog", "ok": true, "rows": [
       {"name": "openai-chatgpt", "fact": "auth oauth2 · not signed in",
        "blocked": null, "effort": false, "priority": false}]}

**Why a second read and not a field.** brazen bl-6feb severed its preset
catalog from its routing table: `bz --list-providers` — the `providers` answer
— now lists only the rows the operator named in `config.toml` plus the
built-in presets a credential resolves for, so a preset nobody has signed into
is absent from it, and a seat that offered sign-ins off that list alone could
offer none on a fresh wall. The two lists answer different questions of one
row set — *what can run here* and *what can be signed into* — and a row can be
in either without the other (an unsigned oauth preset is catalog-only; a
keyless or keyed row is table-only). A flag on `providers` would have made one
answer carry two memberships; a second kind over the same row shape costs a
seat one parser and one `kind` match. **A seat renders the catalog where its
Login verb is and the table everywhere else** — the picker, the role marks and
every "which rows exist" question stay on `providers`, which is also the list
`is_unknown_row` judges `/model` against (DESIGN §8.3, §9.4).

**Both reads then carry each serving machine's rows, qualified** (§5.7,
bl-7467): after the workspace's own, the same listing from every registered
machine that advertises `bz` and is there — parked on its read and asked, or
busy and answering what it last said (§5.7, bl-3b4b) — each row named
`<row>@<client>` — `{"name": "claude-sub@laptop", "fact": "auth oauth2 ·
signed in", …}`, where *signed in* is that machine's fact. Since edition 30
(bl-471d, §5.7) each such row also states `client` and `row`, the two halves
of its name, and a seat reads those rather than the name.

Seen on a seat: a fresh wall's `/providers` answering nothing, `/catalog`
listing the oauth presets with *not signed in*, `/login <row>` completing, and
the row then appearing in `/providers` as *signed in*. Under a server linking a
brazen before 0.0.19 the catalog answers no rows (brazen exits 78 to a
target-less `--login` there), never a refusal — the same empty-is-unanswered
reading every brazen listing here carries.

### 9.28 The rail says which cards are procedure runs (bl-55ea)

**`reply/rail` cards gain three optional keys**, one edition under §3.2, no
major: `procedure` — the workflow binding that forked the child, read off its
own dispatch commit's `Procedure:` trailer (litany bl-2854; `user_message` for
a titler, `worker_flush` for a compactor, `worker_return` for a verifier);
`role` — the role its founding subject records; and `landed` — the flat file
the parent's newest `landing: <file> [<child>]` commit consumed its return as
(litany `docs/DESIGN_PROCEDURES.md` §4), `title` for a titler. Each is absent
where it has none, so a subagent a model dispatched reads exactly as it did.

**Why the rail and not the transcript.** A procedure run belongs at a
position in the conversation — the ruling (lernie bl-454d) paints it as a
marker on the message that fired it, never as a row of the conversation list
(§9.7 as amended by bl-009a) — and the rail already answers positions: a card
hangs under its provenance notch, and the notch carries its chat seat (`row`,
`cut`). The three facts ride that card rather than a second list because a
second list would be a second placement of the same children. The content of
what landed is the card's own `tail` — for a finished child, the last thing it
said — so nothing is read twice and the landed file is named, never copied.

### 9.29 A conversation's provider, model, effort and lane are its own (bl-2ee3)

**Two new ops, one field gained on a reply in use, edition 34, and `PROTOCOL`
does not move** — §3.2 applied, §9.24's shape exactly. A server stating an
edition below 34 refuses `binding` and `clear-binding` in band by name and
never writes the key; a seat greys the control on the hello's `edition`.

**The ruling** (operator, 2026-12-21): provider, model, effort and options are
*per chat, never per workspace*. §9.13 and §9.14's three writes — `model`,
`effort`, `priority` — address a workspace and a **role**, and write the
assignment every conversation on the lineage resolves at its next step
(§9.12), so changing one conversation's model changed all of them. Those three
ops and `roles` stand unchanged, as what they always were: **the workspace's
default for a role**, which a conversation runs until it is given a binding of
its own, and keeps following while it has none.

**The mechanism is litany's model mark** (its ARCH §4.3, upstream bl-246f; at
the pin since litany 0.0.16): `refs/litany/model/<agent>`, a blob of four
fields overlaid on the role's entry at every step boundary. Nothing new was
built under the wire. DESIGN §9.4 carries the server's side.

**The act: `request/binding` and `request/clear-binding`**, one
`Action::Binding { workspace, agent, binding }` on the pin/unpin precedent —
the op token is the direction.

```json
{"op":"binding","workspace":"ws","agent":"c-1",
 "provider":"codex","model":"gpt-5.4","effort":"high","priority":true}
{"op":"binding","workspace":"ws","agent":"c-1",
 "provider":"codex","model":"gpt-5.4","effort":null,"priority":false}
{"op":"clear-binding","workspace":"ws","agent":"c-1"}
```

- **All four fields, every time.** The mark is a whole binding: a knob it
  does not carry means *none requested*, never *keep the role's*. So there is
  no per-field op — one would make the server copy the other three out of the
  role's entry behind the operator's back — and a set missing `provider`,
  `model`, `effort` or `priority` is refused naming the field rather than
  read as *off*. A seat changing one control sends the four it is showing.
- `effort` is `"low"`, `"medium"`, `"high"` or `null` (no level; the
  provider's default), the `effort` op's own vocabulary and its own spelling
  of absence. `priority` is a boolean; `false` is the provider's default lane.
  `provider` is a row name as `reply/providers` spells it, `<row>@<client>`
  included (§5.7).
- **Gated as the workspace pick is, in its words** (§9.13's *they gate a
  control, never a write* still holds for the two knobs): a provider row the
  workspace's routing table does not have, a row whose protocol cannot carry
  a turn, and a model id that cannot stand as a plain word each refuse before
  anything runs. litany checks neither, so without the gate the refusal would
  arrive as the conversation's next step dying.
- It takes effect at the conversation's **next step boundary**, stands until
  set again or cleared, and governs **that conversation only** — not its
  children, whose roles have their own entries. Nothing is committed to a
  lineage, so no other conversation's next step reads anything new.
- The reply is the ordinary `reply/outcome`: litany's captured run. An agent
  the workspace has not got, and a role its followed config declares no entry
  for, come back in litany's words and precede the write. An unknown
  workspace or conversation refuses at the chokepoint's one resolution (§8).
- `/binding <provider> <model> <low|medium|high|off> <on|off>` and
  `/clear-binding` on the line; both are `control` rows of `reply/help`, so a
  seat-class client owes each a control (§9.15).

**The read rides `reply/governing`, grown `binding`** — beside
`workflow_mark`, for its reason: the governing answer is *which config
governs this conversation*, and the model binding is part of that answer.

```json
"binding": {"role":"worker","provider":"codex","model":"gpt-5.4",
            "effort":"high","priority":true,"marked":true}
```

The body is a `reply/roles` row (§9.14) — `role`, `provider`, `model`,
`effort`, `priority`, spelled by the same function — with one key more:
`marked`, `true` when the conversation's own mark answered and `false` when
its role's entry on the resolved commit did. `effort` is the stored word or
`null` and may be a word outside the gesture's vocabulary, exactly as a roles
row's may. `binding` is `null` when the role has no entry there (a state
litany refuses to step in); a reader that never heard of the key, and a server
below edition 34 that never wrote it, are the same absence. The mark half is
read live whatever `at` named, as `workflow_mark` is. **Derived, never
scraped**: `config_edit::branch::model_mark` reads the same ref litany's
resolver reads.

**What a seat may choose from is already on the wire.** `request/providers`
answers the workspace's routing table — each row's name, whether it is blocked
and why, and whether it takes `effort` and `priority` (§9.13) — and
`request/models` answers the model ids one named row offers. No new read.

**What it does not solve.** A conversation not yet started has no id and so
no mark: `prompt` still births it on the role's entry, and a seat that wants
a new conversation on another binding sends `binding` once the start's
receipt names it — before its first step if it is quick, and the role's
entry governs that step if it is not. And the mark does not reach a
conversation's children.

### 9.30 Text for people says the plain thing (bl-53a8)

**No shape moved, no edition, and `PROTOCOL` does not move.** A seat repaints
some of what the server writes verbatim — the help roster's `summary` and
`detail`, the `label` on a `reply/board` loop, a refusal's sentence — so the
words in those strings are words on the glass.

**The ruling** (operator, 2026-12-21): the code's metaphors do not reach a
reader. Prose says **agents**, **balls** and the **command history**; it does
not say fleet, board, trail, drone, watcher, alarm, disband or arm.

**What stays.** Every spelling the wire reads: op and verb tokens (`fleet`,
`disband`, `board`, `arm`, `clear-trail`), field names (`drones`, `fleet`,
`standing`), step tokens on an ops row, a config file's own keys. A usage
line and a backticked verb in a `detail` name an op and keep its spelling.
These strings are displayed and never parsed, by this server or by any seat,
so re-wording one is not a wire change.

**What holds it.** `boundary::help::tests` reads every roster row's prose
outside backticks and refuses those words; the loop label is pinned by
`fleet::facts::tests`.
### 9.31 A conversation row says how many agents under it are running (bl-b85c)

**One field gained on a reply in use, edition 35, and `PROTOCOL` does not
move** — §3.2 applied. A server stating an edition below 35 never writes the
key, and a reader takes its absence as `0`.

`reply/conversations` rows gain `running`, a number, always written:

```json
{"root_id":"c-1","depth":0,"members":4,"direct":2,"running":2,
 "state":"live","stoppable":false,"stop_children":true}
```

- **What it counts.** The agents **below** this row's own agent, at any
  depth, that hold a driver right now — `live` or `in-flight`, the predicate
  `stoppable` reads (§3.1). The row's own agent is not counted: `stoppable`
  is that one, so a seat wanting "working here, itself included" adds the
  two. A procedure child (§9.28) is in no row and in no count, as it is in
  neither `members` nor `direct`.
- **Why it is a field.** The answer is the whole forest (§9.7), so the count
  was already derivable — fold `stoppable` over the deeper rows beneath a
  row. `state` cannot be folded, being the badge aggregated over that same
  subtree. A seat painting collapsed roots would redo the fold per row over
  rows it is not showing; `members` and `attention` are rollups for the same
  reason.

**Two facts asked for beside it, and not added** (lernie bl-bbfa asked for a
chat list that says balls held and whether a conversation ever had
sub-agents). Neither can be derived without inventing state:

- **Balls held by a conversation's agent.** DESIGN §3.2: a claim is stamped
  with the **workspace** name, by yog's start flow and by the world's `bl`
  shim alike, so no fact anywhere records which conversation picked a ball
  up. The one conversation-level ball is the start flow's goal stamp, which
  the row already carries as `ball` — at most one, never a set. The balls a
  workspace holds ride `reply/workspaces` and `reply/workspace-balls`. A
  per-conversation count wants a pickup record litany or balls would have to
  write; a yog-side registry is what §3.2 refused.
- **Whether a conversation has ever had sub-agents.** A child is listed for
  as long as its branch exists, at rest or not; it leaves only when it is
  deleted, and then nothing records that it was there and nothing is left to
  open. So "has sub-agents to unfold" is `direct > 0`, already on the row,
  and it stays true after every child has finished. "Ever, deleted ones
  included" has no home.

## 10. Open questions (living)

- ~~The follow/streaming frame shape~~ — settled by bl-b6fa (§3): every answer
  is a frame stream terminated by a zero-length frame, so a follow-class read
  is the general path with more frames.

  **And it has its consumer now (bl-73e7).** `Query::Follow` is the first read
  that answers more than one frame — `Query::Invocations` is follow-class and
  still answers exactly one — so the shape this row settled ahead of any payer
  was finally spent, and it cost nothing it had not already promised: no
  version, no flag, no second reader. The one thing it did cost was on the
  *server* side and was not priced here: `Answerer::answer` had to become lazy
  (an iterator, not a `Vec`), because a materialized answer must be finished
  before its first frame can be written and a read that answers as the world
  changes never finishes.
- ~~Whether a seat holds one connection across gestures~~ — **settled by
  bl-ccf7: it dials per ask, and the server already loops.** Two facts decide
  it. The listener's connection thread is `while let Ok(Some(request)) =
  read_value(…)` — request, reply stream, terminator, again — so a held
  connection is not a wire change, a framing change or a server change: it is
  `Seat::ask` keeping the `StreamOwned` it currently drops, and it can be taken
  the day it pays. And it does not pay yet: nothing polls. `yog seat` is
  one-shot by construction, and the seat that *would* poll is the window, which
  §9.7 says is not a seat until a ruling lands. Holding a connection ahead of a
  poller would buy a reconnect ladder, a liveness question and a
  connection-scoped identity — REMOTE §4 derives the client per request
  precisely so none of that exists — in exchange for a handshake nobody is
  paying yet. The criterion for revisiting is stated rather than felt: **when a
  seat's ask rate exceeds human cadence.**

  **Re-asked and kept by bl-ae05, now that a poller exists.** The window is that
  seat, and its rate is one pass per 500 ms over its standing set — which is
  human cadence by construction rather than by luck, and the criterion is
  therefore still unmet. Nothing was added to hold a connection: a handshake per
  ask on loopback is microseconds, and the reconnect ladder, the liveness
  question and the connection-scoped identity a held connection buys are all
  still costs with no payer. Revisit when a surface needs a rate an operator
  could not read at — which is what a follow-class read is for, and it holds its
  own connection by asking (§3).

  **Revisited, and one lane now stands (operator ruling 2026-08-22, bl-73e7).**
  The streaming transcript tail is the surface that needs a rate an operator
  could not read at, and it holds its connection by asking — exactly as this row
  said it would. Note carefully **what that did not change**, because the row's
  whole argument was about the costs a held connection buys and none of them was
  bought:

  - **Per-request identity stands, everywhere, this read included** (§4). A held
    read is *one request*: the certificate is read at its first frame and the
    scope is spent at connect, the same moment and on the same terms as a
    one-frame answer's. There is no connection-scoped identity and nothing
    remembers a peer between requests.
  - **The pull model stands for every human-cadence read.** The standing set is
    still connection-per-ask at 500 ms, and it is still the *fallback* for the
    tail itself — a seat that loses the lane keeps the chat.
  - **No reconnect ladder and no liveness protocol.** The lane re-asks; a stream
    that ended, a subject that moved and a dial that failed are one case. The
    server's own bound is a quiet hold, and a frame written is what discovers a
    peer that went away, so nothing pings anything.

  The criterion is unchanged and still the thing to measure a future candidate
  against. One surface met it. The row stays open because the next one will have
  to argue the same case. **The next one argued it and won (§14.4, bl-5f41,
  operator ruling 2026-09-03; built as bl-09aa):** the attention lane's case is
  the criterion *inverted* — not an ask rate an operator could not read at, but
  an asker that cannot re-ask (a pocketed phone) — and admitting it widened the
  criterion by exactly that much rather than loosening it. Note what it did not
  change, which is the same list this row kept for the follow lane: per-request
  identity stands (the scope is spent at connect, and a held read is one
  request), the pull model stands for every human-cadence read, and there is
  still no reconnect ladder and no liveness protocol — the lane's hold is the
  follow lane's own bound, imported rather than restated, and the seat re-asks.
- ~~When polling graduates to a follow-class query~~ — **settled and built by
  bl-024b**: `Query::Invocations` is the first follow-class read with a
  consumer, and it needed no wire change. ~~What stays open is only whether the
  *transcript* tail follows it.~~ **It did: `Query::Follow`, by operator ruling
  2026-08-22 (bl-73e7, §9.7).** So bl-ccf7's one candidate and bl-c907's second
  are both built, and this question is closed in both halves. The reasoning,
  kept: bl-ccf7 said there was one candidate —
  the live model-call tail (§9 step 1's folded `Stream`), the one read whose
  subject changes faster than an operator looks, every other read being a
  projection of a snapshot the derivation worker republishes on its own
  schedule. **bl-c907 found the second, and it is the one with a consumer: a
  tool host waiting for its next invocation** (§3's routing-frame ruling). It
  needs no wire change either, and unlike the tail it has a caller that cannot
  be written any other way — a poll would be a machine asking a machine, which
  is the ask rate the bullet above set as the criterion.
- **Whether a tool host is a seat**, and whether it should run more than one
  invocation at a time. New with bl-c907, sharpened by bl-024b. A client may be
  both (§2 says the work laptop usually is), and the two are one identity
  holding connections at different moments, which the presence refcount already
  handles. What bl-024b found is that the question is not really about a
  *dedicated* connection: `yog tool-host` executes **serially**, so it holds no
  connection at all while a tool runs, and a second invocation simply waits in
  the mailbox. Concurrency there would want a worker pool on the client and
  nothing on the server — the mailbox already hands out every queued
  invocation at once. Deferred until a host has two tools worth overlapping.
  **The concurrency half is settled by §5.8** (bl-f5cd): a host that pushes
  runs every job at once, and the server's part was the pushing read, not
  nothing. **The seat half stays deferred** — one process for seat and foot,
  and one multiplexed socket per machine, wait on a measured cost (bl-23e5).
- ~~The tool-advertisement schema (the exact shape of name/description/input
  schema)~~ — settled by bl-4e08 (§5.1): three fields, `name` a single path
  component, `description` one string, `input_schema` the JSON Schema verbatim,
  in a `tools.json` document per client. How availability is spelled was already
  settled (§5, bl-bc7c): definitions frozen in the prefix, presence answered at
  invocation.
- Whether pins are world facts or pane facts (§7 defaults them to world, and
  bl-8bbc landed that default — moving a pin is one accessor, not a migration).
- Certificate hygiene: lifetime, rotation cadence, whether the CA distrusts
  or registrations carry the whole revocation load.
- **Whether a seat ever reads a foreign host's per-server policy keys**
  (bl-aaec). §7 routes a workspace's world facts to its host, and since bl-f936
  a glass fact is the seat's own and reaches no server at all; the keys with no
  per-workspace subject (`ceiling`, `prices`) stay the window's own server's.
  Reading — or editing — another host's waits for the first surface that needs
  it.

## 11. Rejections

Recorded so they are not relitigated:

- **A third remote role, grade or channel for inference** (bl-0369, operator
  ruling 2026-11-17). A model call is an invocation a foot serves (§5.7): the
  execution channel is the inference channel. A dedicated "model host" leaf,
  verb family or held connection would be a second executor surface with its
  own lease, its own stop and its own trust story.
- **Sending a provider credential, or a provider's HTTP exchange, across the
  wire** so the server's brazen can use a far machine's sign-in (bl-0369).
  brazen can hand its HTTP to a transport program, and tunnelling that through
  a foot would need no streaming change — but it is the server's brazen that
  signs the request, so the token would have to live on the server, which is
  §8.3's custody line crossed in the other direction.

- **A second in-process face for the local window** — the split is the point;
  one method, one channel (§1.2). Challenged by bl-ccf7 (§9.7) and **upheld by
  operator ruling 2026-08-14 (bl-ae05)**: the challenge was that an in-process
  *transport* to the one `Answerer` is not a face, and the answer was to take
  the front door instead. The window is a wire client of localhost, nothing
  in-process was added, and this entry stands as written.
- **Any in-channel authentication besides the client certificate** —
  passwords, bearer tokens, OAuth flows: each is a secret surface §1.3 exists
  to exclude.
- **A device that joins on its own word** — a pairing code that seats, a
  first-connect ceremony, a "trust on first use" window. *(Amended by §15,
  operator rulings 2026-11-11: this entry rejected every in-channel
  enrollment, and §15.1's offer is one.)* What stays rejected is the half that
  mattered: nothing a device says seats it. An offer is minted by an
  operator-grade seat, its claim earns a certificate that is **held** and
  refused everything, and only the operator's `approve` — against a
  confirmation word both ends compute — creates the registration. The one
  certless thing the listener answers is that single claim (§15.2).
- **A wrapper meta-tool — one declared tool carrying an untyped payload**
  (bl-71d0, reasons in §5.2). It loses emission-time validation, since the
  provider validates the wrapper and not the call inside it, and it makes the
  adjudication chokepoint parse a payload before it can see what is being
  asked. Its one virtue, discovery without a server-side change, is what `load`
  already delivers. Host-qualified names (§5) are the answer that costs no
  verb.
- **A hosts list on the invocation — fan-out by broadcast** (bl-71d0, §5). One
  adjudication decision stands for one execution on one machine; a list makes
  it stand for N, with one refusal, one deadline and one capture to describe
  all of them. Fan-out, if it ever pays, is a distinct tool making sub-calls
  through the same chokepoint, never an overload of `invoke`.
- **Shipping the server's world fold across the wire** (bl-71d0, §5) — handing
  a remote executor the server's composed env (`LITANY_HOME`, `XDG_STATE_HOME`,
  DESIGN §16.2) so its tools "see the same substrate". Those paths exist on the
  server and nowhere else; the executing end supplies its own environment, and
  substrate access is a tool the executing end advertises or a server act.
  This is the client-side twin of the next entry.
- **Syncing or mounting the world at clients** (network filesystem, rsync,
  shared checkout) — the world never leaves the server; clients receive
  replies, not files. Two full servers over one networked disk is the
  instance-coordination shape DESIGN §14 rejects, kept rejected.
- **Per-tool or per-verb ACLs in v1** — registration is workspace-grade
  trust; a finer policy layer is speculative until a second human exists.
  **Unamended by bl-1dd3, which was checked against it** (§4.2): the foot grade
  is two values with a fixed gesture set each, in the code, with nothing an
  operator writes per verb or per tool — a policy layer is the thing with a
  place to put a rule, and this has none. Adding an `Action` adds no row
  anywhere; the foot set is enumerated, never subtracted from.
- **MCP inside the server** (bl-1dd3, §5.4) — a second vocabulary on the
  surface §3 keeps down to one, and a transport yog would have to speak to
  reach a box it does not administer. MCP's place, when something pays for it,
  is **thrall-local**: the foot is an MCP client on its own box and
  re-advertises what it finds as ordinary §5.1 elements, so the ecosystem
  arrives without the server learning a word of it. Deferred, not v1.
- **A "server" noun, or a per-server config object, on the client** (bl-aaec)
  — the client-side unit is the workspace by operator ruling; a per-server
  object would make the noun mean two things and reintroduce discovery
  through the channel. A server dissolves into the address inside each entry.
- **A client-side unit whose workspaces are discovered through the channel**
  (bl-aaec) — what a box participates in is what its entries state; what a
  host permits is what its registrations state; participation needs both,
  the same two-sided shape as certificate possession against issuer trust. A
  reads-what-it-could-join discovery surface is the convenience flow §1.4's
  posture exists to exclude, and it would derive the client's roster from a
  set the server owns — drift with an authority on the other end of a wire.
- **A credential deposit act — sign in at the seat, ship the credential to
  the host's workspace** (bl-61bf, §8.3). The browser UX would be native, but a
  bearer credential rides a boundary payload: yog reads it at the seat,
  transports it, and writes it at the server — custody at three points where
  DESIGN §5.1 #22 rules yog touches a credential at none — and the seat mints
  a durable secret, which §6 rules a client never holds (key material and RAM,
  nothing else). The server-side act buys the same capability with no secret
  in channel.
- **A paste-back completion arm for browser-only rows** (bl-61bf, §8.3) —
  **OVERTURNED by bl-0127** (operator ruling 2026-11-20; §8.3, *One command
  line*). The payer this entry said to wait for arrived: a row on a foot's
  machine with no device endpoint and nobody at the box. What the entry
  objected to did not have to be built, either — the code rides a second
  command line, so no child's stdin opened and the streamed-piped class is
  still stdin-null. The entry as it stood, kept for the reasoning: the
  seat's human copying the redirect landing back into the stream. It would
  give the login surface its first INPUT path — a boundary act feeding a
  child's stdin, and a change to the streamed-piped spawn class, which is
  stdin-null by design (DESIGN §8.3) — to serve a flow the vendor's own device
  flow supersedes (bl-c5fe). Revisit only for a provider with neither a device
  flow nor a reachable redirect, once one exists with a payer; until then the
  stated operator port-forward is the remedy.

## 12. The four-component split (adopted 2026-08-28, bl-37fd)

Operator ruling: the harness becomes four separately installed components
meeting only at the wire; brazen stays the provider adapter beneath the
server *(and, by the 2026-11-17 ruling, beneath any foot that advertises it —
§5.7; it is still no fifth component and has no wire presence of its own)*. This section is the ruling's home — the components, the invariants and
the order live here; every other section keeps describing the tree as it
stands and is amended by the ball that moves it.

- **yog** — the standalone server: holder of the world, the balls, the
  conversations. No UI, no execution. **Landed** (bl-7942): what was `yog serve`
  is the whole binary, and the verb is gone with the second face it named.
- **lernie** — the seat: the window and the seat-client face, extracted into
  their own crate and repo (bl-0716, **landed** — the crate's first landing is
  the wire client and the verb over it; the window is filed in that
  repository's own store, because it needs a reply vocabulary the seat had not
  had to own). The crate name flips at a version
  fence: litany's line under it ended at 0.0.11, the seat's begins at
  0.1.0, and both READMEs state the fence — the published record carries two
  eras of the name, and the fence is the one disambiguation rule. **Read
  every `lernie` in yog's tree against it**: a bare one names the seat or
  this ruling, and one bound to a `0.0.x` version names litany at that
  release.
- **litany** — the agent loop, renamed from lernie (bl-9905, upstream
  bl-2f58) and pinned exactly; `Cargo.toml` is the pin authority and no version
  is restated here. The rename took three durable-state
  surfaces with it and shipped no compatibility shim: `LERNIE_HOME` →
  `LITANY_HOME`, the XDG harness subdirs `.../lernie` → `.../litany`, and the
  in-workspace mark namespace `refs/lernie/*` → `refs/litany/*`. yog's nested
  world (DESIGN §16.2) carries all three, so a world founded before the fence
  needs the migration recorded there; yog refuses to seed over one rather
  than founding a rival empty home beside it.
- **thrall** — the foot: §2's tool host severed into its own installable
  (bl-1dd3), carrying a foot-grade certificate — advertise and execute only,
  no ask, no act. The name is likewise held. **The protocol half has landed
  here**: the grade is §4.2, the component and the local execution corpus it
  owns are §5.4, and founding the repo is the ball's other half.

Two invariants ride with the ruling:

1. **Front door only.** Every execution is transported over the real wire —
   real socket, real handshake, real leaf — extending §1.2's bl-ae05 ruling
   from the window to execution itself. No in-process executor, and no
   unix-socket second transport in v1: one transport, one code path, no
   place to hide the bug.
2. **Ship inert.** A yog with zero registered thralls is valid and is the
   default. The server is structurally incapable of executing anything until
   a thrall is registered — even a single-box install registers its local thrall
   as an explicit operator act. A tool call with no thrall to route to
   refuses in band (§5's use-is-attempt), which is the posture working, not
   an error state.

Consequences the ruling fixes, each landed by its own ball: with the front
door extended to execution there is exactly one invocation pipeline —
adjudicate → mailbox → execute → capture — and the server's driver keeps no
local executor (bl-fe61); tool locality is host-qualified and subject-local,
with the server's world fold never shipped across the wire (bl-71d0);
separately installed ends make version skew possible for the first time, so
the handshake carries a protocol version and a mismatch refuses fail-closed,
naming both versions (bl-a670). With the versioned wire, this document
becomes the protocol authority all four components implement against, and
each repo's DESIGN governs only its own component.

Migration order (strangler; each step ships green): thrall founded (bl-1dd3,
landed) → litany renamed (bl-9905, landed; the pin lives in `Cargo.toml`)
→ seat severed (bl-0716, landed) → yog drops the UI and goes inert by default
(bl-7942, **landed** — the order is complete).

**The window's deprecated release was never cut, deliberately.** This order
gave yog's window one release of overlap while the seat crate was stood up. The
operator pulled the cutover trigger with every component's publish batched into
ONE coordinated moment, which makes a deprecation release a publish nobody
consumes — and the only deployments are the operator's own dev box and one
server, neither of which needs the overlap. So bl-7942 dropped the window
outright rather than deprecating it, and the strangler's middle step ended one
release earlier than planned.

Supersessions, so stale prose is not read as live: §8's "one crate, one
multi-call binary" is **era-stamped in place** and describes what bl-7942
deleted; §11's rejection of a separate client crate is lifted in place above.
And DESIGN §11 — the UI structure — is **retired** by bl-7942, with a reading
rule at its tombstone for the sentences elsewhere in that document that still
describe a face.

### 12.1 The phone is one more box (bl-15bd; the name, bl-bc0e)

**Operator ruling 2026-08-30, its NAME reversed 2026-10-08:** the Android app
ships all three runnable components — the seat, the foot, and the server — each
gated behind an explicit **bootstrap** rather than auto-started. **It is named
lernie** (operator ruling 2026-10-08, bl-bc0e; yog-android bl-5331): the
program an operator runs, on a desk or on a phone, is the user interface, that
is the seat, and the seat is lernie wherever it runs — yog names the server.
The 2026-08-30 ruling named the app yog, and that half is withdrawn here, in
place, so the authority does not keep a sentence the consumer has left; the
package id stays `dev.yog` on the consumer's own §9 reasoning (a release
channel makes an id a one-way door), and nothing on the wire moves. The default
bootstrap is the offer: a seat or a foot dialing a host server on material it
claimed with its own key (§1.4, §15.1). Running the server *on the phone*
is allowed, and is the deliberate non-default choice.

**This document is not amended by it, and that is the point.** A phone is one
more box — it holds §8.2 entries, presents a leaf, is scoped by its §4.1
registrations and graded by §4.2 like every other client. §1's canonical scene
already had it: *"a phone seat talks to a conversation."* The app is a
**packaging** of components this section already names, and it adds no noun, no
verb and no protocol. The one thing worth writing down is what an app that
ships three components does *not* get to invent:

- **Which component a launch runs is derived, never stored.** No material and
  nothing runs; the grade on the certificate says seat or foot (§4.2). So
  making a phone a tool host is **offering it at foot grade**, not
  tapping a setting on the phone — there is no stored choice that could
  disagree with the certificate. The first-run surface has no button, on
  purpose: §1.4 stands on a phone exactly as it stands on a laptop, and a
  button that acquired an identity would be the in-channel bootstrap that must
  never exist.
- **The wire is §3's, whole.** The app states its version and its request in
  one breath and confirms the server's on the way to the answer, refusing a
  mismatch fail-closed in the server's own sentence (§12's bl-a670). It
  replays the vendored corpus in **both** directions — a client that only
  sends requests still decodes the request fixtures — and §3's third rule
  reaches *inside* an envelope, so a frame stating a rung that client does not
  spell is refused rather than flattened into the shape it has.
- **A local server on the phone is a platform question, not a protocol one.**
  Nothing in the Rust half stops it: yog cross-compiles for
  `aarch64-linux-android` with the whole substrate in the graph and no C
  toolchain acquired. Two rungs do, and neither is here — Android ships no
  `git`, and yog's world seeds shell shims its own agents run into app-private
  storage, which that platform has refused to execute since API 29. The second
  is yog's own shape and is filed as bl-6a6a; the app offers the bootstrap,
  states both blockers in the operator's terms, and starts nothing.

Work lands in the Android repository with its own tracking; this section is
yog's record of the ruling and of what the wire owes a phone, which is nothing
it does not already owe a laptop.

**The parity ledger's asks land in §9, not here** (bl-b7d9, the first of them).
The phone's ledger is a list of facts a list-shaped seat needs and yog does not
answer; each one is a payload question about what the server can *say*, which is
§9's subject, and each is owed to every seat the moment it is owed to one. The
sentence above is the test: an ask that is really about a phone would be an
amendment here, and none has been.

**Interface parity between the seats is its own contract, and its authority is
`docs/PARITY.md`** (bl-80c1): each client is judged against the help table's
op roster — classified `control`/`machine` at the table and published through
the vendored corpus — by its own accessibility inventory, never against the
other client. Deliberate absences are cited exemption config in the client's
repo, loud and machine-checked in both directions.


## 13. The punched wire — retired (§15.4; bl-7a14)

**Retired entire by §15** (operator rulings 2026-11-11), and the code is
deleted with it: the rendezvous loop, the punch, the held connection and its
ping, the DHT client, and the files `rendezvous.key`, `rendezvous.pub` and
`pairing.salt`. A server whose wire root still holds those files ignores them.
The headings below stand so that every citation of this section still
resolves; the text they held is in this file's history.

What the section was: three rulings of 2026-08-31 — no rented anchor, no
publicly dialable listener, a hole-punched data path — and the design that
followed from them. What ended it is what it measured (§13.8): the pair the
design existed for, a phone on cellular CGNAT reaching a home box on
residential NAT, punches over UDP and does not punch over TCP on the
operator's carrier, and the wire is TCP. A path that cannot be re-made is not
reachability, so §15 reverses ruling 2 and the server listens on a stated,
forwarded port.

### 13.1 The physics, restated under the rulings

*Retired.* Presence and signalling rode a commons; carriage had no box to ride
and was shipped without.

### 13.2 The DHT rendezvous

*Retired.* Both ends were pure clients of the BitTorrent mainline DHT, finding
each other through signed, sealed BEP 44 items keyed from a shared salt.

### 13.3 The punch is the data path

*Retired.* TCP simultaneous open from one fixed port, carrying the wire
directly.

### 13.4 Held connections — §10's criterion is met

*Retired.* A punched stream was held between asks and pinged through its
silence. A connection is dialled, and one that says nothing for two minutes is
gone (§5.1); a client keeps the line that worked for the run (§15.3).

### 13.5 What it costs, named

*Retired.*

### 13.6 The carriage rung, parked

*Retired.* The relay was never built. §15.2 names the exit a TLS-intercepting
network would need instead.

### 13.7 Rejections and open rulings

*Retired.* Its first rejection — a forwarded port and a dynamic name — is now
the design (§15).

### 13.8 What bl-a9b0, bl-0da2 and bl-65dc measured

*Retired, and the finding stands:* cellular CGNAT to residential NAT punches
over UDP and not over TCP on the operator's carrier. It is the evidence §15's
first ruling cites.

## 14. Attention without a push path — the pocketed phone (bl-80d0)

> **Read against §15** (bl-7a14). This section was reasoned while §13's
> punched wire stood. Where it says a *held* or *punched* connection, read a
> dialled one a client keeps for the run (§15.3); there is no idle ping. Its
> rulings stand as ruled. One of its refusals (§14.3, a dialable box for
> push) leans on §13's rulings 1 and 2, of which §15 reversed the second —
> that refusal is the operator's to re-rule, and is not re-ruled here.

Attention is DESIGN §6's derived predicate — an unacked notify, a
conversation that failed in a way the loop cannot mend at a tip you have not
seen, an exhausted budget, a conflict, mail nobody is driving, a held tool
call, a raised flag — and on this wire it
exists only as an **answer**: `Reply::Attention`'s queue rows and the
rollups inside `Query::Workspaces`, each computed per ask under the asker's
scope (§9.7). **A turn that merely came to rest is not a member** (bl-778e):
it is the row's `quiescent` state on `Query::Conversations`, never a queue row,
and opening or messaging it is its seen. This is a membership change, not a
shape change — no field, token or spelling moved and `stopped` still means *a
rest that is your turn*, now only ever a wounded one — so it is neither an
edition nor a bump: a reader that tolerated an empty `rows` is unaffected. The server initiates nothing toward a client — §3's posture,
restated by §13 as the punch: both ends arrange a connection, neither is
dialled cold. So a phone seat learns its turn has come at its next read, and
a phone in a pocket performs none: the platform ends a backgrounded app's
sockets and schedules it nothing. The gap is real and it is
platform-shaped. On Android exactly three things wake a sleeping app — an
OS-scheduled job, a foreground service that never slept, and the OS
vendor's own push relay — and no wire design adds a fourth. The design
space below is that list, entire.

**The reframe: the wire needs no push path, because a standing ask already
is one.** This document dissolved push-versus-pull once (§3: the streaming
form is not a second form; §5.5): a follow-class read is an ask that
stands, and every frame after the first is still an answer to it. What a
pocketed phone lacks is not a channel the server could push down — it is
the *right to keep its ask standing*, and that right is the operator's to
grant on the phone (a foreground service is exactly that grant), never the
server's to manufacture. So the design is one small lane plus an honest
ladder of what a phone does with it, and this ball's own title survives
byte for byte: attention exists only when a client asks; the ask may stand.

### 14.1 The attention lane (landed, bl-09aa)

**`Query::Attention`, answered as a sequence by an intake that can hold.**
The wire spelling does not move: the query and `Reply::Attention` stand as
they are, and — exactly as `Query::Follow` already behaves — an intake that
cannot hold a connection is answered with the answer as of now, one frame,
which is today's read byte for byte. What the lane adds is the holding
intake's cadence: the first frame is the answer at connect, and a further
frame is written whenever that asker's answer **changes**, discovered at
the derivation worker's own republish — no new clock, no new watch, no
server-side subscription noun. The scope is spent at connect and the
identity is per request, a held read being one request (§4, the same terms
the follow lane and §13.4 already hold on).

**Frames replace; they never append.** The opposite of §5.5, on §5.5's own
argument: the append flip existed because a transcript answer grows with
the conversation and re-sending it was quadratic. An attention answer is a
handful of small rows that grows with nothing, so a delta encoding here
would buy a fold contract to save bytes that never multiplied. A seat
paints the last frame it holds, and a seat that drops the lane re-asks and
is whole on its first frame — the same no-reconciliation property, had for
free.

**Liveness is not this lane's to invent.** On a §13.4 held punched
connection the idle ping at its stated cadence (§13.7's ruling 3 owns the
number) is what proves the peer; on a direct connection the follow lane's
bounded-hold discipline applies unamended — the hold ends, and the lane
re-asks, a stream that ended and a dial that failed being one case (§10).
Severability is the follow lane's too: nothing runs for a seat that never
holds the lane, and a foot never reaches it (§4.2).

**Two things the design as written did not price, both found in the building
and both paid here.**

**The bump.** `PROTOCOL` went to **10**. No field moved and no spelling changed, so
the corpus ledger — which records field signatures — could not have caught
this: frame *count* is not a signature. But §3's rule is the authority and the
preface's own words are exact — a bump is for *"what a spelling already in use
is taken to say"*, and `attention` now says a sequence. A seat built against 9
would read the first frame and then wait on a terminator up to a hold away,
which is a hang no sentence explains; the handshake is strict equality, so the
bump converts that silence into the upgrade prompt. This is also what makes
"the wire spelling does not move" and "no seat is surprised" hold at once: the
spelling is the same, and no build that predates the lane can connect to find
out.

**The age is a clock reading, not a change.** Every queue row carries
`age_secs`, which is `now - last_action`, so an answer compared *with* its ages
in it differs at every republish — and the §7.2 full sweep republishes every
15 s whether the world moved or not. Taken naively the lane would therefore
have degraded into a 15 s poll, writing a frame to say only that it is later
now, on the one seat whose battery is the whole reason the lane exists. So the
change comparison is over the answer with its ages zeroed and the frame carries
this moment's. That is the only projection in the lane, and it is not a second
definition of the answer: it is the answer without its clock.

**Change is found where the answer's inputs already are.** The derived trees
and `ui.json`'s `seen` watermarks are the whole of what the queue reads, and
both are inside the published snapshot — the worker adopts the document on its
own watch. So a look whose cell holds the very pointer it last computed from is
finished before it starts, an acknowledgement made on the seat's *other*
connection empties the lane at the next republish, and the lane itself watches
nothing.

**The lane addresses nothing, which is why it needs no fall-through.** A follow
answers `None` for an address that will not resolve and the one-frame answer
words the refusal; attention names no workspace and no conversation, so there is
nothing to resolve. A seat registered in nothing is answered a lane whose frames
are empty — §4's absence, said as a stream — rather than a refusal.

### 14.2 The ladder on the phone

Three rungs, each an operator's choice, and whose work each is — §12.1
holds, so the app halves land in the app's own repository:

- **Rung 0 — the foreground read.** The status quo, stated: a seat on glass
  asks at cadence; pocketed, it learns at the next look. Not a defect to
  paper over — it is the whole answer for an operator who treats the phone
  as a glass they pick up, and it costs nothing.
- **Rung 1 — the scheduled fetch.** App-side only, no wire change, and the
  default. The app schedules the platform's own periodic work; each run
  performs one ordinary ask — direct or punched, `Query::Attention`, one
  frame — and paints the rows as a local notification. The OS owns the
  cadence: a fifteen-minute floor, batched into Doze maintenance windows,
  hours apart in deep sleep. Zero new trust and zero server work; the
  punch's seconds-cold first contact (§13.5) is invisible inside a
  scheduled job. What it does not solve is timeliness, and it cannot — that
  bound is the platform's, not the design's.
- **Rung 2 — the held lane.** The timely choice: a foreground service holds
  one §13.4 connection with the attention lane standing on it; a frame is
  the wake, and the notification paints the rows the frame carried — no
  second read. In-posture and third-party-free. Its costs are the phone's
  and they are real: a permanent notification (the platform's price for the
  grant), the ping cadence's radio wakes, and vendor task killers that
  fight even granted services. Off by default, enabled as an explicit
  operator act — §12.1's bootstrap discipline.

### 14.3 Shapes attacked and refused

- **Server-initiated contact** — the server punching toward, or writing the
  rendezvous inbox of, a phone at the moment attention fires. It fails on
  physics before posture: a pocketed phone's NAT mapping is dead, its app
  polls no inbox and holds no socket, and a punch needs both ends awake —
  the SYN lands nowhere. Where it could land (a phone on glass) the pull
  already answers. And it inverts §3: the server initiating toward a
  client is the one direction this wire has never had.
- **A third-party wake relay** — the vendor push service, or a UnifiedPush
  distributor. Weighed honestly rather than waved off: it is the *only*
  Doze-proof, zero-battery wake, because the platform blesses exactly one
  always-on socket per device — its own — and a content-free ping
  ("something changed; ask") keeps every attention fact inside mTLS. What
  it costs is the posture itself: an account and a credential held by the
  server, a vendor SDK inside the app, a timing-metadata stream naming
  each moment this operator's server wants this operator's device, and a
  device token that is a durable third-party name for the phone. The
  self-hosted-distributor variant trades the vendor for a publicly
  dialable box, which is §13's rulings 1 and 2 reversed. **Ruled refused**
  (bl-4dea, operator 2026-09-03), and parked §13.6-style behind §14.4's
  criterion rather than deleted — the honest record is that this rung exists
  and what it costs, not that it does not work.
- **An out-of-band adapter** — mail or messaging at attention-fire, riding
  a push channel the operator already carries. Refused: it exports the
  fact out of the wire's mTLS into a channel with its own custodians,
  grows a server-side adapter and a credential where DESIGN §5.1 #22
  says yog holds none, and wakes a mail client, not a seat.

### 14.4 Ruled (operator, 2026-09-03)

Both questions this section queued were put and answered on the same day, each
on the recommendation recorded in its own ball. Neither is open.

1. **Admit the attention lane** (§14.1) as the third follow-class read — filed
   as bl-5f41, **ADMITTED**. §10's held-connection row stands on every candidate
   arguing its own case; this one's case is not a rate an operator could not
   read at but the inverse, an asker that cannot re-ask. It was the one gate on
   the server work, and that work is landed (bl-09aa): the lane is small,
   severable, and the in-posture alternative to every wake-relay shape §14.3
   refuses. Rung 2 consumes it.
2. **The wake-relay class** (§14.3) — filed as bl-4dea, **REFUSED and parked**,
   §13.6-style rather than deleted. The criterion for reopening is stated so it
   cannot be re-argued from taste: reopen only if an operator's actual device
   measurably cannot hold rung 2 **and** rung 1's scheduled-fetch latency bites
   where it matters — bl-a9b0's shape, evidence rather than preference. Until
   both halves are met, the account, the vendor SDK, the timing-metadata stream
   and the durable third-party device name stay out of the posture, and §14.3's
   honest record of what that rung would buy stands as written.

**Component impact.** yog: **landed** (bl-09aa) — the wire intake's held-read
arm answers `Query::Attention` as a sequence beside `Query::Follow`, change
found at the worker's republish, frames that replace, the one-frame answer
untouched for every intake that cannot hold. It cost one thing the design did
not price: `PROTOCOL` is 10 (§14.1). lernie: nothing — the window never sleeps
mid-ask, and it reads attention off `Query::Workspaces`' rollups rather than
this lane. The app: rungs 1 and 2, filed and tracked in its own repository
(§12.1); rung 1 needs nothing from anyone and can land today.

## 15. The public wire and the offer (bl-54d3; operator rulings 2026-11-11)

Three rulings, same day, and each reverses something this document held:

1. **The server listens on a public port.** §13's ruling 2 — *no publicly
   dialable listener at all* — is reversed. The punch measured out as
   unreliable where it mattered (§13.8: the cellular pair does not punch over
   TCP) and a held line that cannot be re-made is not stability. A forwarded
   port and a dynamic name are the boring answer §13.7 rejected; they are now
   the answer.
2. **A new device registers itself, by an offer.** §1.4's *yog carries no
   enrollment, pairing, or account protocol in the channel, ever* is reversed,
   and §8.4's carried envelope is retired with it. The envelope put a private
   key in a QR symbol and on a clipboard; a copy of it was the device.
3. **Smaller, not layered.** §13's rendezvous, each component's DHT client and
   §8.4's envelope are deleted in the act that lands this, not kept beside it.

What survives untouched: the wire is mTLS on the operator's own CA (§4), every
gesture is scoped by the certificate (§4.1), and the boundary gains acts, never
a second surface (§3).

### 15.1 The offer, in the order it happens

**1. An operator seat mints the offer.** `offer` names a workspace, a client
name and a grade — §8.4's three fields, judged by §4.1's same rule — and the
server records a pending offer: a **code** of eight characters from a 32-symbol
alphabet (40 bits, drawn from the system's random source), an expiry ten
minutes out, and nothing else. The alphabet is
`ABCDEFGHJKLMNPQRSTUVWXYZ23456789` — capitals and digits without `I`, `O`,
`0` and `1`, because a code and a word are read by a person. The reply kind is `offered` and carries the
**registration URL**, `https://<host>/yog/register/<code>`, where `<host>` is
the first host the server states (§15.3). That string is the whole of what
travels to the new device, by eye, by paste or as a QR symbol. It carries no
key and no certificate.

**A name is offerable only while nothing was ever issued under it** *(as
built, bl-9ea6)*. The operator CA has no revocation, so a leaf once issued is
good for the CA's life and the only thing between it and a workspace is that
its *name* is seated nowhere. `offer` therefore refuses a name that has a leaf
on this box, a registration, a claim still held, or that is one of this box's
own seats (`yog-client`, `yog-window`, `yog-server`): approving an offer for
such a name would seat whoever already holds a certificate under it. Minting
again under a name whose offer is still open replaces the code. It also
refuses, ahead of the code, a box with no CA key and an address whose port is
`0` — a request only the listener learns the answer to names no host.

**2. The new device claims it, with a key it made.** The device generates its
own ML-DSA-87 key pair and POSTs the public half, as PEM, to the URL — the body
is the one JSON object `{"public_key": "<PEM SubjectPublicKeyInfo>"}`. The server
finds the open offer, signs a leaf for that public key under the offered name
and grade, marks the offer **claimed**, and answers one JSON object:

| Field | Meaning |
|---|---|
| `workspace` | what the entry is filed under on the device |
| `name`, `grade` | as offered |
| `address` | the list a client dials, in order (§15.3) |
| `ca` | the operator CA, PEM |
| `cert` | the leaf just signed, PEM |

The private key never leaves the device. A code that is unknown, expired or
already claimed answers the same `404` with no body: a claim is single-use, and
which of the three it was is not said to a stranger. A body that is not that
object, and a key of any algorithm but ML-DSA-87, answer the same `404` and
spend nothing.

*(As built, bl-9ea6.)* The leaf is the one `WIRE_LEAF` mints — the same
subject (a foot's carries `OU=foot`), `DNS:<name>` and `clientAuth` — signed
by the one `openssl` recipe with one flag more: `x509 -req … -force_pubkey`
over a request made with a scratch key that is then deleted. The device's PEM
is read to DER once; that DER is judged, re-encoded for the tool, and hashed
for the word, so no second parser reads the device's own text.

**3. Both ends show one confirmation word.** It is the first six characters, in
the code's own alphabet, of SHA-256 over the device's public key (DER) followed
by the CA certificate (DER). Exactly: the public key is the DER
`SubjectPublicKeyInfo` (2614 bytes) and the certificate is the DER of
the first `CERTIFICATE` block of `ca`; the digest's first thirty bits are read
five at a time, most significant first, each as an index into the alphabet.
`src/registry/offer/tests.rs` pins it with a vector — a public key and a CA
certificate as PEM, a digest beginning `c2 8b 19 3c`, the word `2LFTUR` — and
every other implementation reproduces that vector. The device computes it from what it sent and what
it was handed; the server computes it from what it signed and what it holds.
An impostor between them — a hijacked name, a proxy that answered the claim
itself — cannot make the two agree, because it does not hold the operator's CA
key and cannot make the device's key its own.

**4. The device dials the wire with its new certificate.** The leaf
authenticates and is **held**: every gesture it sends is refused, in band,
naming the approval it is waiting for. The offer is **proved** — the holder
of the private key has spoken, which a copy of the URL never could.

*(Amended as built, bl-9ea6.)* This step said the leaf was merely *registered
in nothing* (§8.4), and that state is not closed: §4 lets a client registered
nowhere **found** a workspace and auto-registers it as the creator, so an
unapproved operator-grade leaf — a stolen URL's — could have founded one and
run agents in it. Held is stricter and is its own fact: the wire's intake
refuses a held client everything, the founding gesture included, ahead of the
codec. And `proved` is derived rather than marked: it is a claimed offer whose
client has been *seen* (§5's stamp, written at the one door every connection's
bytes pass) at or after the claim. The device proves itself by sending any
request at all — the refusal it earns is the proof.

**5. The operator approves, and only then is the client seated.** `offers`
lists a workspace's pending offers with each one's state and confirmation word.
`approve` names one; it is refused unless the offer is proved, and it seats the
registration `(client, workspace)` exactly as §8.4's act did, which ends the
hold. `decline` voids the offer. The operator's whole job is to read the word
off the new device and approve the row that matches.

*(Amended as built, bl-9ea6.)* This step said `decline` *deletes the offer and
the leaf it issued*. Deleting the server's copy recalls nothing — the
claimant still holds a certificate the CA signed — and it would free the name
for a second offer whose approval then seats the declined holder too. So a
decline of an **open** offer forgets it and frees the name, and a decline of
a **claimed** one keeps both the hold and the leaf on disk for good: that
certificate is refused forever and the name is spent. Offer the device again
under another name.

**The expiry is the code's.** Ten minutes bounds an *open* offer; a claimed
one waits for the operator however long that takes, because expiring it would
be a decline nobody chose.

**Pending offers live on disk**, one small file per name under the state root
(`offers/open/<name>`, `offers/held/<name>`), not in RAM. The hold must
outlive the process that issued the leaf — a restart that forgot it would be
the founding hole above, reopened — so it fails closed across one, and an
open offer survives a restart for what is left of its ten minutes. A claim is
the `rename` from the first directory to the second, which the filesystem
performs for exactly one of two racing claimants: that is the single use.

**The four acts on the wire** *(edition 26; `PROTOCOL` unmoved)*:

| Request | Reply |
|---|---|
| `{"op":"offer","workspace":W,"name":N,"grade":"operator"\|"foot"}` | `{"ok":true,"kind":"offered","url":U,"expires":T}` |
| `{"op":"offers","workspace":W}` | `{"ok":true,"kind":"offers","rows":[{"name":N,"grade":G,"state":"open"\|"claimed"\|"proved","expires":T,"word":"…"}]}` |
| `{"op":"approve","workspace":W,"name":N}` | `{"ok":true,"kind":"approved"}` |
| `{"op":"decline","workspace":W,"name":N}` | `{"ok":true,"kind":"declined"}` |

`T` is unix seconds. A row's `word` is absent until a device has claimed.
All four are operator grade — none is in the set a foot may say (§4.2) — and
each is typable: `/offer <name> [foot]`, `/offers`, `/approve <name>`,
`/decline <name>`.

**What a stolen URL buys.** Claimed before the device: the device's own claim
answers `404`, the operator sees a row whose word matches nothing in front of
them, and declines it — the thief holds a certificate that is held for good,
and the name is spent. Claimed
after: `404`. There is no state in which two parties hold what one offer
issued.

**No rate limiter, by arithmetic.** Forty bits against a ten-minute life is
beyond any request rate this listener serves; what is bounded instead is
resource — a small fixed number of certless connections at once, a request of
at most a few kilobytes, a few seconds to say it. As built: eight connections
per listener, 8 KiB for the head and body together, and five seconds from the
end of the handshake for the whole exchange, one deadline rather than a
timeout per read. Past the eighth, a certless peer is closed with nothing
said.

### 15.2 The registration door is the wire's own listener

**A connection that presents no certificate may say exactly one thing.** The
listener's client verification becomes optional: a peer with a certificate is
the wire, byte for byte as before; a peer with none is offered one HTTP/1.1
request, `POST /yog/register/<code>`, answered and closed. Nothing else is
routed, and a certless peer never reaches `frame` or `dispatch`. One port, one
listener, no second process and no setting.

*(As built, bl-9ea6.)* The request is read by a parser written for exactly
this: the line `POST /yog/register/<code> HTTP/1.1`, a `Content-Length`
header (any case; a request without one is refused, so chunked bodies are),
and that many bytes of body. The answer is `200` with
`Content-Type: application/json`, a `Content-Length` and `Connection: close`,
or a bare `404` — which is also what every malformed request earns, so the
parser has no refusal of its own.

**A public certificate is the edge's, not the server's.** The URL is `https`
on the standard port, which a client verifies against the public web's roots,
and that certificate is held and renewed by whatever fronts the box — a
reverse proxy that forwards the one path to the wire port over TLS, trusting
the operator CA. yog acquires nothing, renews nothing and links no ACME
client. A deployment with no such edge states the wire port in the URL and the
confirmation word carries the whole of the server's authentication, which it
is sufficient for on its own (§15.1 step 3) — *open as built (bl-9ea6): the
server cannot tell whether an edge stands in front of it, and this section
rules out a setting, so `offered` always answers the standard-port URL built
from the first stated host. An operator with no edge adds the port by hand
until this is ruled;* the public certificate is a
second layer and the first-contact route that crosses a network permitting
only the standard port.

**Residual, named.** A network that intercepts TLS cannot carry the wire at
all: mutual TLS does not survive a proxy that terminates it. Registration
crosses such a network; the wire does not. The exit, if it is ever needed, is
the wire inside the edge's HTTPS with the client proving its key by signature
— a different transport authentication, not built, and to be measured before
it is designed.

### 15.3 What a server binds, and the list a client dials

§8 made `address` one line that named both what the server binds and what a
seat dials. They are two facts and this section separates them.

**The server binds every interface on the stated port** whenever its address
names anything other than loopback; reach is the firewall's question. A
loopback address binds loopback, as it always has. The bind no longer resolves
a name at boot, so a box whose resolver is down still serves.

**`address` is a list, one endpoint per line, and `WIRE_HOST` writes all of
it.** §8 already made `WIRE_HOST` a list for the certificate; the file now
carries the same list, each host on the stated port, in the order stated. The
first is the public name and the one a URL is built from.

**A client dials the list in order and keeps what worked for the run.** That
is the whole ladder: the held line, then each endpoint in turn. It is also the
answer to a router that will not hairpin — a box on the server's own network
cannot reach the public name, so the operator states the LAN address second
and a client at home falls through to it. Dialling a private address from
somebody else's network is harmless: whatever answers there cannot present the
operator's CA. Removing the fallback, the day the router is fixed, is
restating `WIRE_HOST` — configuration, and no code.

### 15.4 What this retires

- **§13 entire** — the rendezvous, the punch, the held-line pings as NAT
  keepalive, `rendezvous.key`/`rendezvous.pub`/`pairing.salt`, and the DHT
  client in every component. A server whose wire root still holds the three
  files ignores them.
- **§8.4's `enroll` act and its envelope**, in all three takings (the QR, the
  pasted line, `--into`). `offer`/`offers`/`approve`/`decline` replace the one
  act; they are additions and the removal answers in band, so `PROTOCOL` does
  not move (§3.2) and the ledger stamps an edition.
- **§1.4** now reads: bootstrapping is by offer, minted by an operator-grade
  seat and claimed once. What stays out of channel is the first seat of all —
  the box's own, which the boot provisions — and `yog wire-certs WIRE_LEAF`,
  the hand-carried leaf, which remains for a box with no route to the door.

*(As built, bl-7a14.)* All three are deleted, and `socket2` left the manifest
with the punch. Two things this section did not foresee:

- **§3.2 had no rule for a removal that is not a major**, and its ledger
  refused one. It has the rule now — *retirement*, above — and the ledger
  stamps the three paths at **edition 27**: `request/enroll`, `reply/enrolled`
  and `reply/doctor`'s `rendezvous` object, which went with the loop whose
  counters it carried.
- **`enroll` was also the only gesture that seated a `WIRE_LEAF` leaf**, by
  adopting it, and `offer` refuses a name a leaf was issued under. The
  hand-carried leaf this section keeps is therefore seated by hand —
  `<state-root>/clients/<name>/workspaces/<workspace>` on the box that holds
  the CA — and every refusal that named `/enroll` names that file instead. A
  gesture for it is open, and is not this section's to add.

### 15.5 The certificates are ML-DSA-87, and how a deployment gets there

*(Operator ruling 2026-12-31.)* The wire was minted in ECDSA P-256. An
ECDSA signature gives away the public key that made it, so any one leaf reveals
the CA's; whoever can then break a 256-bit curve signs themselves a client
certificate and is an operator. ML-DSA-87 is the
post-quantum signature standard's strongest parameter set. It is **one constant
and no setting** (`provision::ALGORITHM`): the CA, every leaf and every device
key are the same algorithm.

- **The stack verifies it, and refuses the old one.** The provider both ends
  are built from verifies ML-DSA-87 and nothing else.
  `src/wire/tls/tests/identity.rs` completes mutual TLS under it with an
  ML-DSA-87 CA, server leaf and client key, and proves a P-256 CA and a P-256
  server refused. A client whose own key is P-256 has nothing it may present, so
  it is a peer with no certificate and reaches only the door (§15.2). Every client on rustls' `aws-lc-rs` provider can
  already do its half, whatever algorithm its own key is.
- **A device's private key is 32 random bytes** in the PKCS#8 seed form (RFC
  9881), and the TLS stack derives the public half from them, so making one
  links no crate.
- **The mint needs OpenSSL 3.5 or newer.** An older `openssl`, and the LibreSSL
  macOS ships under that name, refuse the algorithm by name; the server then
  boots with no listener and says so. The container image carries 3.5.
- **It is bigger.** A certificate is about 7.5 KB where a P-256 one was 400
  bytes, and a registration request is about 3.7 KB, inside the door's 8 KiB.

**The rollout, in the order that strands nobody.** A CA is replaced by one act
and distrusts every leaf under the old one, so everything that can move before
it does.

1. **The server learns the algorithm**: the door signs for an ML-DSA-87 key or a
   P-256 one, the mint founds ML-DSA-87, and the wire still verifies both. A box
   already provisioned keeps its P-256 CA and serves every client it served.
2. **Then the clients**: the seat, the foot and the phone make ML-DSA-87 keys
   when they register. After step 1, because a door from before it answers such
   a key `404`.
3. **Each server rotates**: copy its wire directory aside, then
   `FORCE=1 WIRE_HOST=<every host its address file names> yog wire-certs`. This
   deletes every certificate and key in the directory, not only the box's own,
   so each name may be issued again. Registrations are by name and survive.
4. **Each client is given a leaf under the new CA, before the server is
   restarted**: `WIRE_LEAF=<its own name> yog wire-certs`, with `WIRE_FOOT=1`
   for a foot, carried to that box with the new `ca.pem`. An edge that verifies
   the wire against a copy of the CA (§15.2) is given the new one.
5. **The server restarts**, which is when it starts presenting the new leaf and
   trusting the new CA. A device no leaf can be carried to then registers by
   offer, under a **new** name, because `offer` refuses a registered one.
   Restoring the copied directory and the clients' old files, and restarting,
   undoes steps 3 to 5.
6. **Last, the wire refuses P-256**, which is what this build does: the provider
   verifies nothing but ML-DSA-87, and the door signs for nothing else. A server
   takes this build only once it and every client have done the steps above: on
   a P-256 trust root it refuses its every client.
