#!/usr/bin/env bash
# PR text in the format of the release notes, from the pushed commits.
cd C:/dev/doclip
python scripts/changelog.py draft origin/main..origin/release/v0.17.0
cat <<'T'

---

**Draft. Before the merge:** the new interface of the desktop and Android apps (`design/v2/`), change of password and recovery codes, version `0.17.0`, `CHANGELOG.md`, final screenshots and a test of the signed APK on a real phone.

**Merge with a merge commit, not squash:** the lines above link to these commits.

**Android:** whoever installed `v0.13.0` or `v0.15.0` has to uninstall once, because those versions had another certificate. Uninstalling removes the library of the phone.
T
