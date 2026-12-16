# Feather — bounded preliminary study (not server progress)

Pinned [4b152224ca8308c331a00e70dea97e98f6cab9bd](https://github.com/feather-rs/feather/tree/4b152224ca8308c331a00e70dea97e98f6cab9bd); root Apache-2.0 notice and subcomponent caveats in `docs/THIRD-PARTY.md`. This is a **partial** inspection, not the requested full deep study. No performance comparison established.

- **Network:** `feather/protocol/src/codec.rs` (blob `d38217eb32f910c17ec233e5df07348f5eb1d7c6`) keeps staging and compression buffers and encodes frames with VarInts. Buffer reuse is a hypothesis for reduced allocation, not measured speed. **COPY candidate** only after per-file/dependency review and bounded 1.16.5 wire parity.
- **Chunk IO/NBT:** `feather/base/src/anvil/region.rs` (blob `c1901b53c8013d7ebfecea999c520261cc71fef2`) loads gzip/zlib NBT and accepts DataVersion 2586. It limits compressed record length to 1 MiB; upstream needs additional boundary/corruption review. Our separately developed sector-bound guard was tested previously in [49647591244](https://github.com/iZentric/horasio/actions/runs/49647591244), synthetic arithmetic only. **REIMPLEMENT or adapt with attribution**, never on a live world without parity.
- **Entity, lighting, tick loop:** not yet semantically inspected; no claims.
- **Requested component:** no new Feather codec extraction/parity test in this study; existing pinned source/overlay is not proof that the requested new component is integrated.

Hosted upstream release build and selected `feather-protocol` library tests: [study job](https://github.com/iZentric/horasio/actions/runs/49652740308/job/152929698082) **succeeded**; the script fails the job if either command fails. No dedicated benchmark identified. Exact duration and binary size are in the job summary; those details were not retrieved locally. No idle RSS (no server launched). No test here validates Forge, the original client, the hybrid, or plugin compatibility.
