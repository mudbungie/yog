//! **The §3.5 spend family's executors** (DESIGN §3.5, §4.1; REMOTE
//! §9.23; bl-53d1): the one derivation the table read answers and
//! both acts receipt with, and the two write-throughs.
//!
//! **One derivation, three askers.** `/prices`, `/price` and `/ceiling` all
//! answer [`view`]: the table flattened, the bound, and the world's priced
//! spend against it — re-derived from the `ui.json` the act just moved rather
//! than echoed, the `marks` precedent. The spend figure is
//! [`spend::of_world`](crate::spend::of_world)'s fresh walk, because it is the
//! same figure the ceiling's gate compares, and a gate compares against the
//! world as it is (bl-56d5): one walk, on a gesture, never per frame.
//!
//! **Nothing is released by the number moving** (bl-42c7). Past the ceiling
//! the §8.6 consult refuses every tool call in band; it parks nothing, so a
//! `/ceiling` that lifts the world back under the number has no conversation
//! to drive. The next call simply passes, and a conversation that stopped on
//! its refusal is prompted again by the operator.

use std::path::PathBuf;

use crate::spend::{Price, Prices};
use crate::ui_state::UiState;

use super::dispatch::Deps;
use super::reply::{PricesView, Reply};

/// The whole answer, off the durable document and one fresh walk of the
/// world.
pub(super) fn view(deps: &Deps, ui: &UiState) -> PricesView {
    let prices = ui.prices();
    PricesView {
        rows: prices.rows(),
        ceiling: ui.ceiling(),
        spent: crate::spend::of_world(&roster(deps), &prices),
    }
}

/// Write or delete one entry, then answer the re-read table.
pub(super) fn price(
    deps: &Deps,
    ui: &mut UiState,
    provider: &str,
    model: &str,
    rates: Option<Price>,
) -> Reply {
    let mut table: Prices = ui.prices();
    table.set(provider, model, rates);
    ui.set_prices(&table);
    Reply::Prices(view(deps, ui))
}

/// Write or delete the number, and answer the re-read table.
pub(super) fn ceiling(deps: &Deps, ui: &mut UiState, micro_usd: Option<u64>) -> Reply {
    ui.set_ceiling(micro_usd);
    Reply::Prices(view(deps, ui))
}

/// The §3.1 roster, enumerated now rather than read off the snapshot — the
/// gate's own reading (`dispatch::doors`), so the figure this answers and
/// the figure a birth is refused on are one walk over one roster.
fn roster(deps: &Deps) -> Vec<PathBuf> {
    crate::binding::workspaces(&deps.yog_data_root, &deps.world.litany_data_root())
        .into_iter()
        .map(|w| w.path)
        .collect()
}

#[cfg(test)]
mod tests;
