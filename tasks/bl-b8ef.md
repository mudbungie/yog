+++
title = "macOS suite: two 'unbindable address' tests assume port 1 is privileged — macOS binds it"
created = 1796357044
updated = 1796357044
claimant = "Kestrel-mac"
root_commit = "4dca48efee9e480f122f613931435d280a6ddedf"
+++
First macOS run on macos-26 (run 47156439393, tree fba4250e): aws-lc-sys built, 2637 passed, 2 failed — server::tests::a_boot_whose_stated_address_cannot_bind_refuses_and_consumes_nothing and wire::listener::tests::an_unbindable_address_refuses. Both state 256.256.256.256:1, which binding() turns into 0.0.0.0:1; Linux refuses that to a non-root user, macOS (no privileged ports since 10.14) binds it ('yog: wire: listening on 0.0.0.0:1'). Fix the tests: state a loopback port the test itself already holds, which refuses on every platform and for root.