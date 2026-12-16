# Private recovery of branch-cleanup files

The user asked that the raw files removed from the branch remain recoverable
without publishing private data. Commit `405eda02` removed them from the
current branch tree, not from Git history or the default branch. We have not
rewritten history and this recovery does not make the old public files private.

The connected owner's Dropbox now contains `/horasio-private-recovery-405eda02`
with three archives. This is **private owner storage, not a GitHub Actions
artifact**; public Actions artifacts were deliberately avoided. Dropbox reported
no folder shared ID, no shared links, and no explicit shared members on the
three files at the time of verification. These checks are point-in-time, not a
guarantee against future sharing or account compromise. Do not create links or
publish these archives, their contents, or any private game files.

| Archive | Entries | Bytes | SHA-256 of local archive | Dropbox content hash |
|---|---:|---:|---|---|
| `plugins.zip` | 14 plugin JARs | 21409229 | `dce2b3b773c5d271cd5cc393a58c08c3909c78836127bce0fcb711c23b66a22f` | `4c9576d8e1b5057671a9f8bc0b05a2493e896f304f3715f9b2ec394d778d1b4d` |
| `live.zip` | 89 `.live` files | 214905 | `b93e80428d6305d28effb577e5c6001d1b77aa3bad23775281f2ebb8bb5030d0` | `cc08a3083c159d6cc75fce39ef82167b7f0f76499754016c5ee0366e991eae50` |
| `logs.zip` | 970 log/text files | 5069625 | `0144554c1d3c547ecbddb75370e1cba3f2d97559b5122426029b5e8842d7b1c5` | `173fd3a4b6d39a244a569a6f885072367350ac02e56aff8fa936c41ec0eca139` |

Each archive contains a `RECOVERY-MANIFEST.json` with original relative
paths, sizes and SHA-256s. Prior to packaging, every local file's Git blob
hash matched the corresponding `405eda02^` tree blob (1,073/1,073). The ZIP
contents were read back and checked against each entry's SHA-256, and Dropbox's
returned 4 MiB-block content hashes matched independently calculated local
content hashes for all three uploaded archives. This is an upload integrity
check, not a later independent full download or a license audit. Archives were
created locally in ignored `build/private-recovery-405eda02/` and remain in
owner storage; no server was started.

## Original client pack and current blockers

Correction to the earlier archive check: the tiny `build/cuantic-oxi.mrpack`
is **not** the original 90 MB owner pack. The original
`google_drive/CUANTIC-Client-1.7.7.mrpack` matches the connected Drive file's
SHA-1 `1287aca669270df9495012cf2a2990c04996af2a` and was inspected locally.
It has 27 ZIP members and contains none of the eight exact missing JARs by
filename; their expected download metadata is separate. The connected Drive
also lists a larger `.rar` client archive, but its 115,369,045-byte size exceeds
the connector's 100 MiB download limit; its contents are uninspected. Neither
Dropbox nor Drive filename search returned the eight JARs separately. These
checks do not prove the files are absent from all owner storage. Git reachable
history also has no matching filenames. Do not substitute different versions.

A metadata check of upstream Arclight `1.16/1.0.25` reports Forge 36.2.39, not
36.2.42; this is not proof of client or plugin compatibility. The existing
blockers for a test remain: eight verified inputs in a private persistent
cache, a suitable target hybrid, verified isolation from the live server and
a private EULA file reflecting the owner's now-explicit acceptance. The owner
confirmed acceptance for the isolated test after being asked directly; no EULA
file was changed during recovery. See `docs/CURRENT-STATUS.md` and
`docs/VPS-PLAN.md`. No game server or client was started during recovery.
