# Protocol skill

- Treat all network lengths, nesting and decompression as untrusted; enforce
  bounds before allocation. A post-decode bound is not a pre-allocation guard.
- Use pinned 1.16.5 sources and Java or recorded-session oracles, not modern
  packet layouts. Never commit captures containing user data.
- Test round trips and known real wire bytes where available; synthetic fixtures
  must be labelled. Record exact compared scope, versions and run URL.
