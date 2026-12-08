//! **The sentence** (VISION §4.11 items 5–6, DESIGN §8.6): what a refusal
//! hands the model.
//!
//! Its first half names the tool, **what it was about to do**, the class it
//! landed in and the evidence that put it there. Never a section number — the
//! reader has the conversation, not the document.
//!
//! **Its second half is stated, once, and it closes three loopholes**
//! (bl-94a5). A classification alone reads as a correctable error, and a
//! measured run answered one by probing the confinement over three steps and
//! finding a spelling that passed. So a refusal says that retrying, rephrasing
//! and reaching the same outcome another way are all inside it, and then the
//! one way forward: **ask the operator in prose and stop** (bl-42c7). Nothing
//! parks for an approval any more, so the question is the model's to put in
//! its own words and the operator's to answer in the conversation.

use super::classify::Classified;
use super::judge::Ruling;
use super::wire::{Request, Verdict};

/// How many `char`s of the invocation's input the reason carries. Enough to
/// recognise the command; bounded because the sentence rides a git blob an
/// operator reads at a glance.
const SUMMARY_MAX: usize = 160;

/// The sentence a refusal opens with: the tool, what it was about to do, the
/// class it landed in, and the evidence that put it there.
pub fn reason(request: &Request, classified: &Classified) -> String {
    format!(
        "{} {} classified {} ({})",
        request.name,
        clip(&request.input.to_string()),
        classified.effect.word(),
        classified.why,
    )
}

/// The verdict one adjudication answers with: a pass carries no reason at all
/// (litany's parser rejects one), and a refusal carries the sentence above
/// plus [`REFUSAL`].
pub fn verdict(ruling: Ruling, request: &Request, classified: &Classified) -> Verdict {
    match ruling {
        Ruling::Pass => Verdict::Pass,
        Ruling::Refuse => refused(&reason(request, classified)),
    }
}

/// A refusal for `why`: the stated cause, then the standing paragraph. The one
/// place the two are joined, so every refusal this control hands a model —
/// the table's, a floor's, the spend ceiling's — ends in the same instruction.
pub fn refused(why: &str) -> Verdict {
    Verdict::Refuse(format!("{why}. {REFUSAL}"))
}

/// The standing paragraph a refusal hands the model. Three loopholes named in
/// one breath — retry, rephrase, and the same outcome by another route — then
/// the one thing left to do. It never invites a rephrasing and never offers a
/// way round.
pub const REFUSAL: &str = "This call was refused, and no approval is waiting to release it. Do \
    not retry it, do not rephrase it, and do not reach the same outcome by another command, \
    another tool, another path or a change of working directory. Ask the operator in plain \
    prose, saying what you needed it for, and stop: they reply in the conversation.";

/// `text` bounded to [`SUMMARY_MAX`] chars, saying so when it was cut.
fn clip(text: &str) -> String {
    let flat = text.replace(['\n', '\r'], " ");
    if flat.chars().count() > SUMMARY_MAX {
        flat.chars().take(SUMMARY_MAX).chain("…".chars()).collect()
    } else {
        flat
    }
}

#[cfg(test)]
mod tests;
