+++
title = "wire: the mint founds ML-DSA-87 and the wire refuses P-256"
created = 1798781419
updated = 1798781419
priority = 2
root_commit = "4dca48efee9e480f122f613931435d280a6ddedf"
tags = ["security"]

[[blockers]]
id = "bl-895e"
on = "claim"
+++
Step 2 (ops bl-523b). NOT to be delivered until every live client has been moved: see REMOTE's rollout. One algorithm constant; the provider verifies ML-DSA-87 and nothing else; the door refuses a P-256 key.