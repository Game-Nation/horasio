# Parity skill

- Map changed behavior in `tools/port_ledger.json`; use the local real Java
  oracle where legally supplied and independent fixed cases otherwise.
- Report versions, hashes, sample counts, intentional divergences and actual
  CI run URLs. A skipped or blocked gate is not a pass.
- Test Rust debug and release; profile changes only with controlled measurement.
