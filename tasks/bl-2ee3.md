+++
title = "Provider, model, effort and priority are per workspace role on the wire: give one conversation its own binding"
created = 1797907044
updated = 1797907044
claimant = "Unforeseen"
root_commit = "4dca48efee9e480f122f613931435d280a6ddedf"
+++
Seat epic bl-bbfa (lernie's store) rules that provider, model, effort and the priority lane are a conversation's own, never the workspace's. Today the three writes (model, effort, priority) edit providers.yaml on the workspace's config lineage, which every conversation follows at its next step, so changing one chat's model changes every chat's.

litany already has the per-agent override at the pinned version: the model mark, refs/litany/model/<agent>, a whole binding (provider, model, effort, priority) overlaid on the role's assignment at every step boundary, written by the litany model verb. yog spends none of it.

Deliver:
- an act that sets one conversation's binding (the whole four, as the mark carries them) and one that clears it, each one litany model drive, gated by the same provider-row gates the workspace pick passes;
- the binding in force on the governing read, beside the workflow mark: role, provider, model, effort, priority, and whether a mark or the followed lineage answered;
- REMOTE as the authority, the corpus as an edition (no major bump), help rows, tests to the coverage floor.

The choices a seat offers are already served by the providers and models reads. No litany change.