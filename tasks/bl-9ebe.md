+++
title = "deploy: the reconciler reads only the first hundred image tags, so a box stops upgrading at the hundredth release"
created = 1798781683
updated = 1798781683
claimant = "Snobby"
priority = 1
root_commit = "4dca48efee9e480f122f613931435d280a6ddedf"
tags = ["deploy"]
+++
ghcr answers /tags/list a hundred at a time. 103 tags exist; the first page ends at 0.0.115, so noodlezoo says 'on 0.0.115, the newest released version' while 0.0.118 is out. Ask for n=1000. Measured 2026-12-31: bare = 100 tags, last 0.0.115, Link rel=next; ?n=1000 = 103 tags, last 0.0.118. The box's own copy is ~/.local/bin/yog-reconcile and is replaced only by seat.sh or by hand.