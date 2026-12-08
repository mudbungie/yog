//! **The wire version** (REMOTE §3, §3.2): what the integer each end writes
//! in its preface MEANS, and the record of every time it moved. Split off
//! [`super`] at §12's cap.
//!
//! **Since bl-e598 the number is a MAJOR.** It moves only on a breaking
//! change — a field removed or re-typed, a frame's meaning changed under a
//! spelling still in use, a field the server newly REQUIRES on a request —
//! and every additive change ships without it: a new field a reader may
//! ignore, a new word in a vocabulary, a new op, a new reply kind. Those are
//! **editions**, stamped per field path in `corpus/shapes.json` by
//! `make corpus` and stated by the server in its hello (REMOTE §3.2), so a
//! seat discovers what a server can spell instead of being refused for a
//! field it would have ignored. The hello is still strict equality on THIS
//! number, fail-closed, with no negotiation; what changed is what a bump is
//! for. It was 13 → 18 in one week, and four of those five carried nothing
//! but additions.
//!
//! **The number this build SPEAKS is not here, and is in no Rust file at
//! all**: the repo-root `PROTOCOL` file states it and `build.rs` compiles that
//! into the constant included below (bl-3e57). Four repositories FETCH it out
//! of trees they do not build, and a Rust path is not a stable address for
//! that — bl-94a5 split `src/wire/hello.rs` in two and every consumer's release
//! gate silently stopped being able to read it. **The version is never
//! restated anywhere else** (REMOTE §3): a second home for it went five
//! versions stale before anybody noticed.
//!
//! **A second integer IS declared here** (bl-9ced): the newest major yog has
//! PUBLISHED. Nothing outside this tree fetches it — its one reader is the
//! corpus ledger, an ordinary unit test — so it needs no address of its own,
//! and it is stated rather than derived because that reader runs on a bare
//! checkout.
//!
//! **The exact-era ledger is closed and lives in [`exact`].** Versions 4 → 18
//! were taken one integer per wire-visible change; their entries moved there
//! whole when this file crossed the cap, which is the seam the ledger named
//! for itself. From 19 on, an addition's record is its edition stamp in
//! `corpus/shapes.json` and the ball that landed it; a MAJOR bump is a design
//! ball with a migration note (REMOTE §3.2), and its entry is written here.
//!
//! 18 → 19 (bl-e598): **the last bump of the old kind and the first major.**
//! Nothing on the wire moved. What moved is what the integer says: two ends
//! stating 19 agree on every path stamped at or below the floor
//! (`corpus/shapes.json`: 18) and tolerate each other past it — unknown key
//! ignored, absent post-floor key defaulted, unknown word rendered as the
//! unknown it is. That is a change to what a spelling already in use is taken
//! to say — the preface's own — and under the old rule it bumps; under the
//! new rule it is the one kind of change that still does. Taking 19 rather
//! than re-reading 18 is the transition's safety: under bl-bca2's hold no
//! server speaking 19 publishes until every consumer main carries 19, and a
//! consumer carries 19 by the same ball that makes its reader grows-only. The
//! migration that produced the per-path record stamped every path of a shape
//! at that shape's last move — the finer history is [`exact`]'s prose — and
//! nothing mechanical reads a stamp below the floor.
//!
//! 19 → 20 (bl-42c7): **the first major taken under §3.2, and a removal.**
//! The capability control has two verdicts and parks nothing, so the four
//! `held` keys that described a parked call are gone: `reply/agent/held`,
//! `reply/attention/rows/[]/held`, `reply/acknowledged/rows/[]/held` and
//! `reply/follow/tools/[]/held`, each stamped at or below 19's floor on a
//! reply still answered. The floor moves to 33, the edition the major was cut
//! at. The window rule was waived for exactly those four paths by a dated
//! owner's ruling (REMOTE §3.2, which also carries the migration note);
//! `request/answer`, `reply/answered`, the two `held/scopes` keys and
//! `reply/prices/released` are retirements at edition 33 and needed no major.

//! **Edition 19 (bl-53d1, DESIGN §3.5, REMOTE §9.23) — the first post-floor
//! addition, and the shape of every one after it.** `reply/steps` rows,
//! `reply/science` attempts and `reply/rail` notches gained `cost`, and
//! `reply/workspaces` rows gained `spend` — the §3.5 figure's three money
//! keys as one object, absent for an unpriced world — beside the token count
//! each already carried; `reply/prices` and the `prices` read, and the
//! `price` and `ceiling` acts, are new shapes. Under the exact era this was
//! "PROTOCOL 17, once"; under §3.2 it is a stamp, the ledger refuses nothing
//! because nothing vanished or re-typed, and a seat that has not vendored 19
//! reads four optional keys it ignores and three ops it refuses by name.
//! Recorded here because it is the first, so the next lane can see the
//! record an edition earns is one paragraph and a ball id, not a bump.
//!
//! **Edition 20 (bl-9043, REMOTE §8.4, §13.2).** `reply/enrolled` gained
//! `rendezvous_pub` and `pairing_salt` — the server's rendezvous public key
//! and the pairing salt, 32 bytes of hex each, present together on a box
//! holding rendezvous material and absent together on a loopback-only one —
//! so an enrolled device can find its server off the stated address. A seat
//! below 20 reads two optional keys it ignores.
//!
//! **Edition 21 (bl-355c, REMOTE §13.4).** `reply/doctor` gained
//! `rendezvous` — the punched wire's counters as one object, `active`,
//! `published`, `calls`, `punched`, `served` and `last_poll_unix`, all
//! required when the object is present; absent from a process with no
//! listener. A seat below 21 reads one optional key it ignores.
//!
//! **Edition 22 (bl-5276, REMOTE §13.3).** The doctor's `rendezvous` object
//! gained `accepted` — the streams the punch port's standing acceptor served
//! with no call's window toward them. A seat below 22 ignores it; a seat at
//! 22 reads its absence from a 21 server as `0`.
//!
//! **Edition 27 (bl-7a14, REMOTE §3.2, §15.4) — the first retirements.**
//! `request/enroll`, `reply/enrolled` and the doctor's `rendezvous` object are
//! gone, with the act and the punched wire they belonged to. No major: a
//! retired op is refused by name in band, no ask earns the reply kind, and
//! the object was stamped above the floor, so its absence already read as
//! its default. The record keeps the three under `retired` with this stamp;
//! entries 20 to 22 above stand as what they were when written.

// The constant itself is GENERATED, not declared: `build.rs` reads the
// repo-root `PROTOCOL` file — the number's one file-shaped home, at the one
// address a module split cannot move (bl-3e57) — and writes this item.
include!(concat!(env!("OUT_DIR"), "/protocol.rs"));

/// The closed record of the exact era, 4 → 18: prose only.
pub(crate) mod exact;

/// **The newest `PROTOCOL` yog has PUBLISHED**, and therefore the newest a
/// peer out there can be speaking (REMOTE §3, §3.2).
///
/// It exists for one reader: the corpus ledger's rule that *a field or a
/// spelling is removed or re-typed only at a MAJOR bump* — `PROTOCOL` above
/// this number is a bump in flight, and licenses the change (beside a
/// deprecation, `corpus::DEPRECATED`). Under the exact era it judged every
/// moved signature against this floor instead of against the version the
/// record was last generated at (bl-9ced), so a wave of lanes could share one
/// unreleased number; under the major it is read far more rarely, since a
/// gain never consults it at all.
///
/// **How it moves.** A lane that raises `PROTOCOL` leaves this alone unless
/// the number it is raising FROM has shipped; then it raises this to that
/// number in the same edit. `18 → 19` was `PROTOCOL_PUBLISHED = 17`,
/// because 18 never shipped as a server: v0.0.52 spoke 17; `19 → 20`
/// (bl-42c7) is `PROTOCOL_PUBLISHED = 19`, which shipped.
///
/// **What it does not do.** It is not a compatibility window and the handshake
/// never reads it: the wire is still fail-closed on `PROTOCOL` alone, with no
/// negotiation. And it is a stated fact rather than a derived one — the
/// derivation exists (`scripts/protocol-gate.sh read` over yog's newest
/// `v<x.y.z>` tag is what `.github/workflows/release-automerge.yml` already
/// does), but it needs git and a network, and the ledger's gate is an ordinary
/// unit test that must run on a bare checkout. The residual is that a lane
/// which raises `PROTOCOL` after a release and forgets to raise this one is
/// under-strict for one wave, and the pair is read together in one file so the
/// forgetting is visible where the raise is made.
pub const PROTOCOL_PUBLISHED: u32 = 19;
