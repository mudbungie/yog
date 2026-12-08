//! **Why the §8.6 capability family's one act is shaped the way it is**
//! (bl-d255): prose only — nothing in this file is read by a program. The
//! split is [`conversation`](super::conversation)'s.
//!
//! **[`Floor`](super::Action::Floor)** raises or lowers one conversation's
//! capability floor (VISION §4.9's fifth rung, §4.11 item 7, §8.6): under a
//! raised floor every effect class above `read` is refused in band, so a
//! drone keeps reading, keeps its branch and keeps its history, and everything
//! it reaches for is declined instead of executing. Lowering is the symmetric
//! restore — the fold is latest-row-wins, so the two directions are one
//! gesture, never an order anyone has to get right. **Nothing there ever calls
//! stop** — a decline is the model's own in-band tool result.
//!
//! **A verdict is an input to this; it is never a substitute for it.** The
//! monitor rules whether work serves the goal, the capability boundary rules
//! what an agent may ever do. That is why it is its own act rather than a verb
//! inside [`Monitor`](super::Action::Monitor): §4.9's ladder spends existing
//! verbs from the families that own them — notice is `message`, stop is `stop`
//! — and this rung belongs to the capability family.
//!
//! Its `agent` is the conversation the floor is written for. It stands over
//! that conversation **and its whole descent** — the fold matches by hyphenated
//! prefix ([`crate::control::judge::Floors::floored`]) — so flooring a parent
//! floors a subtree without enumerating one, children not yet born included.
