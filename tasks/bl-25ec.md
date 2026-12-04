+++
title = "macOS workflow: macos-14 runner image retired 2026-11-02 — move to macos-26"
created = 1796356886
updated = 1796356887
claimant = "Kestrel-mac"
root_commit = "4dca48efee9e480f122f613931435d280a6ddedf"
+++
GitHub retired macos-14; every macOS run is cancelled in seconds ('macos-14-arm64-us-default is not supported'). runner-images README (2026-12-03) lists arm64 labels macos-15 and macos-26 (macos-latest -> 26). Move .github/workflows/macos.yml and the present-tense doc mention to macos-26; then watch the macOS run — first macOS proof of the aws-lc-rs provider (bl-75ca).