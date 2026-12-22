//! **The model mark's line grammar** (REMOTE §9.29, bl-2ee3) — the two verbs
//! that give the selected conversation its own provider, model, effort and
//! priority lane and take them away again, beside
//! [`workflow`](super::workflow), whose shape they take.
//!
//! `/binding <provider> <model> <low|medium|high|off> <on|off>` and
//! `/clear-binding`. Four words, fixed, and none of them defaulted: the mark
//! is a whole binding, so the line that writes one says all of it — a shorter
//! line would be the reader choosing a level the operator did not type.

use super::parse::act;
use super::{Context, args};
pub(super) use crate::boundary::codec::binding::{BINDING, CLEAR};
use crate::boundary::{Action, Gesture};
use crate::model_pick::{Binding, Effort, LEVELS};

/// The word both closed vocabularies share for *not asked*.
const OFF: &str = "off";
/// The priority lane's other word.
const ON: &str = "on";

/// The set's refusal, one sentence for every way to get it wrong.
fn usage() -> String {
    format!("/{BINDING}: usage: /{BINDING} <provider> <model> <{LEVELS}> <on|off>")
}

/// The family's two lines, by the verb that named one.
pub(super) fn read(verb: &str, tail: &str, ctx: &Context) -> Result<Gesture, String> {
    let binding = if verb == BINDING {
        let [provider, model, level, lane] = *tail.split_whitespace().collect::<Vec<_>>() else {
            return Err(usage());
        };
        let effort = match level {
            OFF => None,
            word => Some(Effort::parse(word).ok_or_else(usage)?),
        };
        let priority = match lane {
            ON => true,
            OFF => false,
            _ => return Err(usage()),
        };
        Some(Binding {
            provider: provider.to_owned(),
            model: model.to_owned(),
            effort,
            priority,
        })
    } else {
        args::none(tail, verb)?;
        None
    };
    Ok(act(Action::Binding {
        workspace: args::workspace(ctx, verb)?,
        agent: args::agent(ctx, verb)?,
        binding,
    }))
}

/// The line one mark gesture spells as.
pub(super) fn spell(binding: Option<&Binding>) -> String {
    match binding {
        Some(b) => format!(
            "/{BINDING} {} {} {} {}",
            b.provider,
            b.model,
            b.effort
                .map_or_else(|| OFF.to_owned(), |level| level.as_str()),
            if b.priority { ON } else { OFF },
        ),
        None => format!("/{CLEAR}"),
    }
}
