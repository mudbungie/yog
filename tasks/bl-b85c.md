+++
title = "The conversations reply says how many agents under a row are running now"
created = 1797908741
updated = 1797908742
claimant = "Unforeseen"
root_commit = "4dca48efee9e480f122f613931435d280a6ddedf"
+++
Seat epic bl-bbfa (lernie) moves a conversation's activity onto its row in the chat list, and asked for three per-conversation facts on reply/conversations.

Added: running - how many agents below the row's own agent hold a driver right now. A rollup over the row's subtree by the same predicate stoppable reads for the row's own agent, so the two cannot disagree. A row's state is the badge aggregated over its subtree and cannot be counted; the only way to count today is to fold stoppable over the deeper rows, which a seat painting collapsed roots has to redo per row. Optional on read (an edition, PROTOCOL does not move).

Not added, and why:
- balls held by the conversation's agent: DESIGN 3.2 rules that a claim is stamped with the workspace name, so no fact records which conversation picked a ball up. The one conversation-level ball is the start-flow stamp, already carried as ball. Inventing the linkage is the registry 3.2 refused.
- has ever had sub-agents: a child stays listed for as long as its branch exists, at rest or not, and leaves only when deleted - after which nothing records it and nothing is left to open. Has children listed now is direct > 0, already on the row.