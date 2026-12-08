//! The §3.5 spend family at its executors (bl-53d1): the read's one
//! derivation and each act's write-through and receipt — driven through the
//! same chokepoint every seat enters.

use std::path::PathBuf;
use std::sync::Arc;

use crate::boundary::dispatch::{Deps, dispatch};
use crate::boundary::reply::Reply;
use crate::boundary::tests::snapshot;
use crate::boundary::{Action, Query, answer::answer};
use crate::cli_outbound::Cli;
use crate::opslog::tail;
use crate::spend::Price;
use crate::ui_state::UiState;
use tempfile::{TempDir, tempdir};

const AGENT: &str = "20260101T000000Z-a1";

/// One yog-owned workspace under a names root the roster enumerates, with a
/// `steps/` tree that has spent $3 on `opus`.
struct World {
    dir: TempDir,
}

impl World {
    fn new() -> World {
        let dir = tempdir().expect("tempdir");
        let world = World { dir };
        std::fs::create_dir_all(world.workspace().join("repo.git")).unwrap();
        world
    }

    fn workspace(&self) -> PathBuf {
        self.dir.path().join("data").join("workspaces").join("alba")
    }

    fn state(&self) -> PathBuf {
        self.dir.path().join("state")
    }

    fn ui(&self) -> UiState {
        UiState::open(self.state().join("ui.json"))
    }

    fn deps(&self) -> Deps {
        Deps {
            litany: Cli::new("/no/such/litany"),
            bl: Cli::new("/no/such/bl"),
            state_root: self.state(),
            home: self.dir.path().join("home"),
            yog_data_root: self.dir.path().join("data"),
            yog_binary: PathBuf::from("/no/such/yog"),
            world: crate::test_support::no_world(),
            snapshot: Arc::new(snapshot(&self.workspace(), "alba", Vec::new(), Vec::new())),
            caller: crate::boundary::dispatch::Caller::default(),
        }
    }

    /// Three million input tokens on `opus` — $3 at the table below.
    fn spent(&self) {
        let step = self.workspace().join("steps").join(AGENT).join("001");
        std::fs::create_dir_all(&step).unwrap();
        std::fs::write(
            step.join("response.json"),
            r#"{"type":"usage","input_tokens":3000000}"#,
        )
        .unwrap();
        std::fs::write(step.join("request.json"), r#"{"model":"opus"}"#).unwrap();
    }
}

fn prices(reply: Result<Reply, String>) -> crate::boundary::reply::PricesView {
    match reply {
        Ok(Reply::Prices(view)) => view,
        other => panic!("a prices reply: {other:?}"),
    }
}

fn price(
    ui: &mut UiState,
    deps: &Deps,
    model: &str,
    rates: Option<Price>,
) -> crate::boundary::reply::PricesView {
    prices(dispatch(
        deps,
        ui,
        "1000",
        &Action::Price {
            provider: "anthropic".to_owned(),
            model: model.to_owned(),
            rates,
        },
    ))
}

fn ceiling(
    ui: &mut UiState,
    deps: &Deps,
    micro_usd: Option<u64>,
) -> crate::boundary::reply::PricesView {
    prices(dispatch(deps, ui, "1000", &Action::Ceiling { micro_usd }))
}

/// A row written is in the receipt and in the next read, priced spend appears
/// the moment the world is priced, and the last delete empties both.
#[test]
fn a_price_write_receipts_the_re_read_table_and_the_world_s_ledger() {
    let world = World::new();
    world.spent();
    let (deps, mut ui) = (world.deps(), world.ui());
    let read = prices(answer(&Query::Prices, &deps, &ui, 0));
    assert!(read.rows.is_empty() && read.spent.is_none());
    let one = Price {
        input: 1_000_000,
        ..Price::default()
    };
    let receipt = price(&mut ui, &deps, "opus", Some(one));
    assert_eq!(receipt.rows.len(), 1);
    assert_eq!(receipt.rows[0].rates, one);
    assert_eq!(receipt.spent.map(|c| c.usd()), Some("$3.00".to_owned()));
    assert_eq!(prices(answer(&Query::Prices, &deps, &ui, 0)), receipt);
    assert_eq!(world.ui().prices(), ui.prices(), "written through");
    let gone = price(&mut ui, &deps, "opus", None);
    assert!(gone.rows.is_empty() && gone.spent.is_none());
}

/// The ceiling's write-through: the number lands in the receipt and in the
/// file, moving it launches nothing (bl-42c7: the consult refuses in band, so
/// no conversation is parked for a moved number to drive), and deleting it
/// reads back as no ceiling.
#[test]
fn a_ceiling_writes_through_and_drives_nothing() {
    let world = World::new();
    world.spent();
    let (deps, mut ui) = (world.deps(), world.ui());
    price(
        &mut ui,
        &deps,
        "opus",
        Some(Price {
            input: 1_000_000,
            ..Price::default()
        }),
    );
    let over = ceiling(&mut ui, &deps, Some(2_000_000));
    assert_eq!(over.ceiling.micro_usd(), Some(2_000_000));
    assert_eq!(over.spent.map(|c| c.usd()), Some("$3.00".to_owned()));
    let lifted = ceiling(&mut ui, &deps, Some(5_000_000));
    assert_eq!(lifted.ceiling.micro_usd(), Some(5_000_000));
    assert_eq!(world.ui().ceiling(), ui.ceiling(), "written through");
    let off = ceiling(&mut ui, &deps, None);
    assert_eq!(off.ceiling, crate::spend::Ceiling::default());
    assert_eq!(world.ui().ceiling(), crate::spend::Ceiling::default());
    assert!(
        tail(&world.state(), usize::MAX).is_empty(),
        "nothing launched"
    );
}

/// The roster reads nothing where no names root exists: an unpriced, empty
/// world still answers.
#[test]
fn an_empty_roster_answers_an_unpriced_world() {
    let world = World::new();
    let (deps, mut ui) = (world.deps(), world.ui());
    let none = Deps {
        yog_data_root: PathBuf::from("/nonexistent/data"),
        ..deps
    };
    let view = ceiling(&mut ui, &none, Some(0));
    assert_eq!(view.ceiling.micro_usd(), Some(0));
    assert!(view.spent.is_none());
}
