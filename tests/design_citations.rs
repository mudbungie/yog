//! The citation guard (bl-43cd): **every `§N` / `§N.M` cited anywhere in
//! `src/`, `docs/STORIES.md`, or `docs/DESIGN.md` itself must resolve to a
//! numbered heading in `docs/DESIGN.md`** — or be a known foreign key
//! (another repo's doc, cited bare).
//!
//! Why this test exists: 2400+ section citations in code are what forbid ever
//! renumbering DESIGN. The sanctioned way to retire a section is a tombstone
//! heading that keeps its number resolvable (the doc's header records the
//! doctrine). This guard turns that promise into an invariant: deleting a
//! heading that anything still cites fails the build, so retirement is safe
//! exactly when this test says it is.
//!
//! Foreign keys: prose cites litany ARCH (`§2.2`, `§4.4`, …) and brazen arch
//! (`§5.5`) bare, without a doc prefix. Those keys are listed in [`FOREIGN`]
//! — lawful only while DESIGN itself has no such heading, which
//! [`foreign_keys_are_not_design_headings`] pins, so the allowlist can never
//! mask a genuine DESIGN section.
//!
//! And the other direction (bl-cdd2): **a `§` belongs in a comment and never in
//! a string.** That half is [`strings`], split off at §12's budget on this
//! seam — one half asks *does this citation resolve*, the other *should this
//! citation be here at all* — and it carries the scanner only it uses.

// The other-direction half. `#[path]` because this file IS the test target's
// crate root, so a bare `mod` would resolve to `tests/strings.rs` — and a
// second top-level `tests/*.rs` is a second test binary, not a module.
#[path = "design_citations/strings.rs"]
mod strings;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Section keys lawfully cited bare that belong to *other* repos' docs:
/// litany ARCH §2.2–§2.11 / §4.3 / §4.4, brazen arch §5.5. DESIGN has no such
/// headings (see `foreign_keys_are_not_design_headings`).
const FOREIGN: &[&str] = &[
    // litany ARCH coordinates, cited bare. §2.5 is caller-supplied pinned
    // documents — the mechanism DESIGN §3.7's instruction freeze rides.
    // §2.7 is litany's compactor toolset — the `write_summary` /
    // `mark_for_deletion` pair REMOTE §5.4 rules a server act (bl-dfce).
    // §2.8 is litany's `docs/DESIGN_CODE_EXECUTION.md` — the `python` built-in's
    // generated `litany_tools` stubs, each a `<driver_target> invoke` of the
    // litany's front door (bl-fe43). Cited with its doc prefix, foreign here
    // because the scanner is deliberately prefix-blind.
    "2.2", "2.3", "2.4", "2.5", "2.6", "2.7", "2.8", "2.9", "2.10", "2.11", "4.3", "4.4", "5.5",
    // VISION.md's §4.5 (spend attribution's join discipline, bl-afc4), §4.8
    // (the control-boundary ruling), §4.9 (the alignment
    // monitor, bl-af1a), §4.10 (the project-delivery contract, bl-2b8c) and
    // §4.11 (the capability boundary, bl-0cea), always cited with their doc
    // prefix ("VISION §4.8", "VISION §4.9", …) — foreign here because the
    // scanner is deliberately prefix-blind.
    // VISION §4.6 (model selection — the policy-table ruling §8.7's birth
    // policy answers) joins them, cited "VISION §4.6" for the same reason.
    "4.5", "4.6", "4.8", "4.9", "4.10", "4.11",
    // REMOTE.md's own rulings — §1.2 (one method, one channel), §1.3 (the
    // channel is mTLS), §1.4 (bootstrapping is out-of-channel) and §1.5 (the
    // workspace is the trust domain, bl-8bbc) — always cited with their doc
    // prefix ("REMOTE §1.4"), foreign here for the same reason VISION's are:
    // the scanner is deliberately prefix-blind, and DESIGN §1 has no
    // subsections at all (bl-b6fa).
    "1.2", "1.3", "1.4", "1.5",
    // REMOTE.md's build-sequence residuals — §9.7 (the read path, bl-ae05),
    // §9.8 (the act path, bl-4841) and §9.9 (the roster's last-activity stamp,
    // bl-b7d9) — cited the same prefixed way. DESIGN's own §9 stops short of
    // all three today, which [`foreign_keys_are_not_design_headings`] is what
    // keeps honest: the day it grows one, this entry fails rather than masking
    // it.
    // §9.14 joins them (bl-2410): the workspace's role assignments, whose whole
    // argument — why `providers` was the wrong shape, why a raw-text read was,
    // and why nothing set is an answer — lives there rather than in the
    // variant's own doc.
    // §9.15 joins them (bl-8758, cited by bl-dc3f's own bump note): the
    // correction that the *rule* bumps the protocol version and the corpus
    // ledger only enforces what it can see — which every later bump on a shape
    // whose signature had stood still is an application of.
    // §9.19 joins them (bl-2291): the `prompt` door's *sign in first* — a
    // refusal that widened without a shape moving, cited "REMOTE §9.19" from
    // DESIGN §8.1 as the seat's half of the ruling.
    // §9.20 joins them (bl-e59e): the trail row's `client` — the identity that
    // made the act — cited by number from three other repositories and from
    // §12's row for the guard that keeps the number unique.
    // §9.23 joins them (bl-d13d): the wire's half of the spend ruling — the
    // cost field beside every token count, and the price/ceiling door — cited
    // "REMOTE §9.23" from DESIGN §3.5 and from VISION §4.5. It was §9.20 until
    // bl-1732: it landed the same evening as bl-e59e's trail ruling and the two
    // took one number, and the duplicate resolved in favour of the number three
    // other repositories already cite, so this one took the next free number at
    // the end of §9 rather than shifting §9.21 and §9.22 out from under theirs.
    // `tests/doc_headings.rs` is the guard that keeps a second collision out.
    // §9.11 and §9.21 join them (bl-9ced). §9.21 is the birth role on the
    // prepare rung — `Prepared.role`, `litany prompt --role` and the sign-in
    // door reading it — cited "REMOTE §9.21" from DESIGN §8.1 and from the
    // door's own module. §9.11 is the corpus ledger's granularity ruling, whose
    // amendment §9.21 carries: the ledger refuses against the PUBLISHED
    // protocol floor rather than against the version the record was last
    // generated at, which is what lets a wave of lanes share one unreleased
    // number.
    // §9.22 joins them (bl-dd88): the learning loop made reachable — the two
    // new ops and the one new reply kind, and why none of them moves the
    // protocol version. DESIGN's own §9.6 carries the server-side half, so a
    // reader following either prefix lands where the argument is.
    // §9.24 joins them (bl-b680): the workflow mark made reachable — the mark
    // grown onto `reply/governing`, the set/clear pair, and why the lineage
    // browse is the enumeration a selector needs. Cited "REMOTE §9.24" from
    // DESIGN §8.2's verb table and from the modules that carry it; DESIGN
    // §9.4 carries the server-side half.
    // §9.25 joins them (bl-7ada): a remedy is named by the seat's slash verb,
    // never by a pane, an editor or a file — cited "REMOTE §9.25" from the
    // pick gate's refusal and from DESIGN §9.4's account of it.
    // DESIGN §9 is "Config editing write paths" and stops at §9.6, which the
    // sibling test keeps honest.
    // §9.27 joins them (bl-c6e3): the sign-in catalog read beside the routing
    // table, after brazen severed the two — cited "REMOTE §9.27" from DESIGN
    // §8.3's login-pane rules, which carry the server-side half.
    // §9.28 joins them (bl-55ea): the rail's child card says when it is a
    // procedure run — cited "REMOTE §9.28" from DESIGN §5.1 #30, which carries
    // the derivation.
    // §9.29 joins them (bl-2ee3): one conversation's own model binding —
    // cited "REMOTE §9.29" from DESIGN §9.4 and §8.2's verb table, and from the
    // modules that spell the two ops and the field.
    // §9.30 joins them (bl-53a8): text for people says the plain thing —
    // cited "REMOTE §9.30" from the help table's own guard test.
    // §9.31 joins them (bl-b85c): the conversation row's `running` count —
    // cited "REMOTE §9.31" from the row model, its codec and their tests.
    "9.7", "9.8", "9.9", "9.11", "9.14", "9.15", "9.19", "9.20", "9.21", "9.22", "9.23", "9.24",
    "9.25", "9.27", "9.28", "9.29", "9.30", "9.31",
    // REMOTE.md's §14 family — §14.1 (the attention lane, bl-09aa) — cited
    // prefixed ("REMOTE §14.1") like every other foreign key. DESIGN §14 is
    // "Rejections" and has no subsections at all, which the sibling test keeps
    // honest: the day it grows a §14.1, this entry fails rather than masking it.
    "14.1",
    // REMOTE.md's §15 family — §15.1 (the offer) and §15.2 (the registration
    // door), bl-9ea6, and §15.3 (what a server binds, and the address list a
    // client dials, bl-52ae) — cited prefixed ("REMOTE §15.3") like every
    // other foreign key. §15.4 joins them (bl-7a14): what the offer retires.
    // DESIGN §15 is the retired implementation epic and has no subsections,
    // which the sibling test keeps honest.
    // §15.5: the certificates' algorithm, and its rollout.
    "15.1", "15.2", "15.3", "15.4", "15.5",
    // REMOTE.md's §5.4 — the thrall and the local execution corpus, and since
    // bl-dfce the home of the ruling that the compactor's procedure pair is an
    // server act yog answers itself. Cited "REMOTE §5.4" like the rest; DESIGN
    // §5 has no subsections, which the sibling test keeps honest.
    // §5.6 joins it (bl-8016): the bounded lease, the exhausted one answered
    // in doubt, and the swallowed capture re-posted. Cited "REMOTE §5.6"
    // everywhere, and the same sibling test keeps DESIGN §5 subsectionless.
    // §5.7 joins them (bl-d414): a capture as N posts, cited "REMOTE §5.7".
    // §5.8 joins them (bl-f5cd): the pushing read, cited "REMOTE §5.8".
    "5.4", "5.6", "5.7", "5.8",
    // lernie DESIGN's §6.4 — the seat's reasoned exception to §10.1's
    // one-image-per-component ruling (lernie bl-18c7) — and §6.3, the seat's
    // install line on a mac, which §6.4's argument rests on. Cited prefixed
    // ("lernie DESIGN §6.4") from §10.1, where the two documents are made to
    // agree (bl-df1f). DESIGN §6 is "The attention model" and has no
    // subsections at all, which the sibling test keeps honest: the day it
    // grows one, these entries fail rather than masking it.
    "6.3", "6.4",
    // REMOTE.md's §13 family — the punched wire, retired by REMOTE §15.4
    // (bl-7a14) and standing there as tombstone headings. What still cites
    // it prefixed is the edition record in `wire::hello::version`, whose
    // entries 20 to 22 name §13.2 and §13.4 as the sections they were built
    // against. DESIGN §13 is "Deliberate interpretations" and has §13.0,
    // §13.1 and §13.3 only, which the sibling test keeps honest: the day it
    // grows a §13.2 or a §13.4, these entries fail rather than masking it.
    "13.2", "13.4",
];

/// Parse a section key (`digits`, optionally `.digits`) starting at `i`;
/// returns the key and the index just past it, or `None` if no digit follows.
fn key_at(s: &[char], i: usize) -> Option<(String, usize)> {
    let mut j = i;
    let mut out = String::new();
    while let Some(c) = s.get(j).copied().filter(char::is_ascii_digit) {
        out.push(c);
        j += 1;
    }
    if out.is_empty() {
        return None;
    }
    if s.get(j).copied() == Some('.') && s.get(j + 1).copied().is_some_and(|c| c.is_ascii_digit()) {
        out.push('.');
        j += 1;
        while let Some(c) = s.get(j).copied().filter(char::is_ascii_digit) {
            out.push(c);
            j += 1;
        }
    }
    Some((out, j))
}

/// Every `§`-citation key in `text`, mapped to the `path:line` sites using it.
fn cite(text: &str, path: &str, out: &mut BTreeMap<String, Vec<String>>) {
    for (n, line) in text.lines().enumerate() {
        let s: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < s.len() {
            if s.get(i).copied() == Some('§')
                && let Some((k, j)) = key_at(&s, i + 1)
            {
                out.entry(k).or_default().push(format!("{path}:{}", n + 1));
                i = j;
                continue;
            }
            i += 1;
        }
    }
}

/// The numbered-heading key set of DESIGN.md (`## N.` and `### N.M` lines).
fn headings(design: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in design.lines() {
        let rest = line
            .strip_prefix("## ")
            .or_else(|| line.strip_prefix("### "));
        if let Some(r) = rest {
            let s: Vec<char> = r.chars().collect();
            if let Some((k, _)) = key_at(&s, 0) {
                out.insert(k);
            }
        }
    }
    out
}

/// Every `.rs` file under `dir`, recursively. Forgiving reads, like the
/// glyph guard's sweep: a vanished path yields nothing, and
/// [`the_sweep_is_not_vacuous`] is what keeps "nothing" from passing.
pub(crate) fn rust_files(dir: &PathBuf, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = entry.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

fn cited_everywhere() -> BTreeMap<String, Vec<String>> {
    let mut cites = BTreeMap::new();
    let mut files = Vec::new();
    rust_files(&PathBuf::from("src"), &mut files);
    files.push(PathBuf::from("docs/STORIES.md"));
    files.push(PathBuf::from("docs/DESIGN.md"));
    files.sort();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        cite(&text, &f.display().to_string(), &mut cites);
    }
    cites
}

#[test]
fn every_citation_resolves() {
    let design = std::fs::read_to_string("docs/DESIGN.md").expect("DESIGN.md");
    let known = headings(&design);
    let cites = cited_everywhere();
    let dangling: Vec<String> = cites
        .iter()
        .filter(|(k, _)| !known.contains(*k) && !FOREIGN.contains(&k.as_str()))
        .map(|(k, sites)| {
            let head: Vec<&str> = sites.iter().take(3).map(String::as_str).collect();
            format!("§{k} ({} sites, e.g. {})", sites.len(), head.join(", "))
        })
        .collect();
    assert!(
        dangling.is_empty(),
        "citations with no DESIGN.md heading — retire sections behind a \
         tombstone heading, never by deletion:\n{}",
        dangling.join("\n")
    );
}

#[test]
fn foreign_keys_are_not_design_headings() {
    let design = std::fs::read_to_string("docs/DESIGN.md").expect("DESIGN.md");
    let known = headings(&design);
    let shadowed: Vec<&&str> = FOREIGN.iter().filter(|k| known.contains(**k)).collect();
    assert!(
        shadowed.is_empty(),
        "FOREIGN keys now exist as DESIGN headings; remove them from the \
         allowlist: {shadowed:?}"
    );
}

#[test]
fn the_sweep_is_not_vacuous() {
    let design = std::fs::read_to_string("docs/DESIGN.md").expect("DESIGN.md");
    let known = headings(&design);
    let cites = cited_everywhere();
    let sites: usize = cites.values().map(Vec::len).sum();
    assert!(known.len() >= 40, "only {} headings parsed", known.len());
    assert!(sites >= 1000, "only {sites} citation sites found");
    assert!(
        cites.keys().any(|k| k.contains('.')),
        "no dotted subsection citations parsed"
    );
}
