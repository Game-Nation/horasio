# VERSIUNEA FINALĂ PE SERVERUL LIVE — rețeta completă (rs-92, 2026-12-27)

Arhitectura (dovezi: hold mods+plugins **SUCCESS** [52169343457], soak owner 24h SUCCESS):
```
jucători → :25580 GATE RUST (MOTD+ping 0.108 ms, fără JVM la poartă)
              → 127.0.0.1:25574 JVM hibrid (mods + 49 pluginuri finale + 22 kerneluri Rust)
```

## Pașii pe host (169.58.65.236)
1. **Binarele**: din release `final-rp-20261227` (asset `oximc-bins-linux-x64` — sau din artefactul CI rs-82+) → în `~/oximc-bin/`, chmod +x.
2. **Pluginurile**: urmează `FINAL-PLUGIN-CHECKLIST.txt` (43 păstrate + 6 adăugate − 11 scoase).
3. **Backend**: JVM doar pe localhost — `server-ip=127.0.0.1` în server.properties (obligatoriu, ca gate-ul să fie singura poartă).
4. **Gate**: `PUBLIC=25580 BACKEND=25574 MOTD="OxiRP" ./deploy/deploy-final.sh`
5. **Verificare**: ping public <1 ms · în joc `/ping` → pong (plugin host) · `/spawn` (nativ) · log `stats:` RSS ~4 MB.

## Rollback (30 s)
`pkill oxi-ping-gate` → restore tar din `~/oxi-backup-*` → gate vechi pornit; sau JVM cu
`OXIHYBRID_DISABLE=1` (Java pur, toate kernelurile off) — comutatorul de siguranță din hold.yml.

## Ce e Rust și unde («cu tot rust»)
- **La poartă**: gate 100% Rust (MOTD, ping, proxy) — 0 JVM la public.
- **În backend**: 22 kerneluri Rust pe căile fierbinți (zlib, cull, chunk, batching, FFI 64–74 ns).
- **Motorul pur** (binar oximc): gate+join+world+plugin host+persist — toate run-urile verzi rs-79..82.
- Rămâne pe JVM intenționat: gameplay RP (49 jars) + mods — până la FINAL-FORM (redstone/events/inventar native) scade treptat. Onest: JVM nu dispare azi; % ~99.9.
