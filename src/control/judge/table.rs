//! The **shipped default table** (VISION §4.11 item 6): what the control says
//! about a class when the operator has said nothing. Its own file beside the
//! vocabulary that names the classes and the fold that reads the operator's
//! own answers — three things, three homes.

use super::Ruling;
use crate::control::classify::Effect;

/// The class → ruling table: **everything passes except loss and credentials**.
/// An unattended drone is there to work, so the classes that are the job pass,
/// and only irreversible loss and credential access decline in band: those two
/// are what a drone must not decide for itself.
///
/// **Nothing holds** (bl-42c7). A class this table does not pass is refused in
/// band, on the server's own leg and a routed machine's alike, and the refusal
/// tells the model to ask the operator in prose. Two mechanisms narrow or widen
/// it, and both are the operator's:
///
/// - a workspace's own `capability.yaml` — `table:` / `  open-world: refuse`
///   (see [`Policy`](crate::control::policy::Policy)); absence is this table and the file
///   is the override;
/// - the alignment monitor's revoke rung raises a per-conversation floor, under
///   which every class above read is refused ([`Floors`](super::Floors)).
///
/// **The unreadable class passes too.** [`Opaque`](Effect::Opaque) is what the
/// classifier says when it could not read a routed invocation at all; it used
/// to park for the operator (bl-72bd), and with no park left the choice is
/// between refusing every routed tool nobody vouched for and letting it run.
/// It runs. A workspace that wants it closed writes `table:` / `  opaque:
/// refuse`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table;

impl Table {
    /// This class's ruling.
    pub fn ruling(effect: Effect) -> Ruling {
        match effect {
            Effect::Read
            | Effect::TargetWrite
            | Effect::Process
            | Effect::OpenWorld
            | Effect::Opaque => Ruling::Pass,
            // The two rows the operator has yet to confirm (bl-42c7): flip
            // either to `Pass` here and the shipped default follows.
            Effect::Destructive | Effect::Secret => Ruling::Refuse,
        }
    }
}

#[cfg(test)]
mod tests;
