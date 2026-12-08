//! The capability boundary's executors: the floor's writer, the detached
//! nudge, and the refusal a workspace that requires a confinement layer
//! nobody has earns. The fixture every beat in the sibling files is written
//! against is [`world`], split off at §12's cap.

/// The bare workspace repo every beat acts inside.
mod world;

use world::{AGENT, World};

use super::*;
use crate::boundary::reply::Reply;
use crate::cli_outbound::Cli;
use crate::control::policy::CAPABILITY_YAML;
use crate::opslog::{DETACHED_EXIT, tail};
use std::path::PathBuf;

/// The §4.11 item-8 confinement refusal — its own file at §12's cap.
mod confinement;

/// The §4.9 fifth rung's floor — its own file on the same seam its writer is
/// split along (bl-94b4).
mod floor;

/// The §8.2 nudge over this family's own launch (bl-9bef).
mod nudge;
