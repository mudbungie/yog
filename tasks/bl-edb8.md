+++
title = "wire: refuse P-256 — the provider verifies ML-DSA-87 and nothing else (HOLD: deliver only after REMOTE 15.5 steps 1-5)"
created = 1798781419
updated = 1798781779
claimant = "Snobby"
priority = 2
root_commit = "4dca48efee9e480f122f613931435d280a6ddedf"
tags = ["security"]

[[blockers]]
id = "bl-895e"
on = "claim"
+++
Step 2 (ops bl-523b). NOT to be delivered until every live client has been moved: see REMOTE's rollout. One algorithm constant; the provider verifies ML-DSA-87 and nothing else; the door refuses a P-256 key.