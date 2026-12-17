# Horizon

- Repo: https://github.com/horizon-rust/horizon
- License: NOASSERTION on GitHub; site says GNU LGPL v3 or later (conflict, not resolved)
- Last commit / push: 2026-12-17T04:08:25Z
- What it is: Client rewrite of Minecraft Java 26.3 in Rust (not a server). Not relevant to the server tick path.
- Components: Metadata only. Client-side; NOT READ. Excluded from the server study.
- Rule: no code is copied from a card without a compatible license in our repo (our repo has no LICENSE file yet).

## Decision
DESIGN-ONLY: ideas may be studied; no code copied.

Updated 2026-12-04 from GitHub API metadata and one file read where stated.

## STUDY-22 component read (2026-12-17, GitHub API, no code copied)
- Head SHA read live: `948d05e5a8938862e05f340d235e8401a0730213` (horizon-rust/horizon-server; licence MIT).
- Repository content: README.md and LICENSE only. The engine (`horizon-rust/horizon`, `horizon-engine`) is the code; it is NOT in the study list, so its workflows and benchmarks are a GAP, not a completed review.
- Upstream claims (README): targets Minecraft Java 26.3, claims more than 300 parity tests against the real game, and points to docs/server-next.md in the engine repo for benchmarks against vanilla and Pumpkin (not read here).
- Decision: SKIP for components until the engine repo is added to tools/ci/study_repos.tsv and read.
