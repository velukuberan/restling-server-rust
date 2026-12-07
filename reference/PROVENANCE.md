# Reference Snapshot Provenance

`reference/python/` is a frozen, read-only copy of the Python implementation of
Restling Server. It is the behavioural baseline for the Rust port.

## Source

| Field | Value |
| --- | --- |
| Repository | https://github.com/velukuberan/restling-server |
| Commit | `3af529ed6ac6d0b667335c82ceec89d765ef81d3` |
| Commit date | 2026-12-05 21:59:59 +0530 |
| Commit subject | RS-003: Security and acceptance remediation (#14) |
| Milestone | RS-003 — user management and authentication (system roles only) |
| Snapshot taken | 2026-12-07 |
| Tracked files | 148 |
| License | GPL-3.0 (same as this repository) |

## How it was created

    git -C <path-to>/restling-server archive 3af529ed6ac6d0b667335c82ceec89d765ef81d3 \
        | tar -x -C reference/python

`git archive` exports only files tracked at that commit; no local, untracked or
environment files are included.

## Rules

- Do not edit files in `reference/python/`. Fixes and new features belong in the
  Python repository.
- The Rust implementation must match the behaviour of this snapshot unless a
  deliberate, documented difference is recorded.
- The nested `.gitignore` is part of the snapshot and only applies inside
  `reference/python/`.

## Updating the baseline

1. Delete `reference/python/`.
2. Export the new commit with the command above.
3. Update the Source table in this file.
4. Commit as a single change: `chore: bump reference baseline to <short-hash>`.

The diff between baselines shows exactly what the Rust port must catch up on.
