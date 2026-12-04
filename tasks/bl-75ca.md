+++
title = "Post-quantum key exchange on the wire: rustls provider ring -> aws-lc-rs (X25519MLKEM768), lift the aws-lc-sys ban"
created = 1796349907
updated = 1796349908
claimant = "Kestrel-yog"
root_commit = "4dca48efee9e480f122f613931435d280a6ddedf"
+++
Owner ruling 2026-12-03: lift the aws-lc-sys ban. rustls' ring provider has no post-quantum key exchange; aws-lc-rs has the hybrid X25519MLKEM768. Swap the wire's named provider (src/wire/tls.rs) to aws-lc-rs with prefer-post-quantum, keep it named explicitly, amend deny.toml / AGENTS.md rule 6 / DESIGN / Containerfile, add handshake tests (peer offering only X25519MLKEM768; peer offering only X25519). PKI and signature algorithms out of scope. brazen/litany pins untouched.