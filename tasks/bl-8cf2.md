+++
title = "brazen =0.0.26 + litany =0.0.23: yog's outbound LLM HTTPS offers X25519MLKEM768 first — the embedded adapter leaves rustls' ring provider for aws-lc-rs, and the docs that say two providers are on stop saying it"
created = 1796350932
updated = 1796350933
claimant = "Kestrel-pins"
root_commit = "4dca48efee9e480f122f613931435d280a6ddedf"
+++
brazen 0.0.26 (upstream bl-f02a) hands ureq an explicit aws-lc-rs provider with prefer-post-quantum; litany 0.0.23 is the parity move (its pin is =0.0.26). Bump both exact pins, confirm one brazen in the lock and rustls' ring feature off, amend Cargo.toml / AGENTS.md / deny.toml / Containerfile / src/wire/tls.rs wording that still says ureq switches on ring. ring stays as yog's own direct dependency (offer code + SHA-256, bl-9ea6).

Gates: tests (make check, 100% coverage) · docs · alignment (docs/DESIGN.md).