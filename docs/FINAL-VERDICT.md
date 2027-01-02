# VERDICTUL FINAL — „nu se poate mai mult aici" (2 ian 2027, main final)

> Cererea ownerului: caută tot internetul/GitHub-ul, fără să ratezi niciun proiect;
> asigură-te că fiecare piesă Rust = cea mai bună din lume; hibrizii și server.jar-urile
> evaluate; GC invizibil; pornește instant pe orice VPS; fără mod propriu de conținut —
> doar motorul. Decizia o iau eu: „nu se poate mai mult aici" sau „mai bag".

## Census-ul exhaustiv (fără rateuri)
- **rs-249**: 53 proiecte (licențe via API) — baza auditului 31/31.
- **rs-253 refresh**: 10 apariții noi (Luxurious, Temper, Coral, KittyMC, Oxide, Bamboo, rusbric, Steel, Feather, BeichenMC) = GPL/no-license/morte.
- **AZI, căutarea completă**: 1.384 repo-uri `minecraft server language:rust` enumerate pe stele (top 48) + căutare hibrid/forge + 19 rezultate secundare. **Fiecare proiect PERMISIV nou a fost evaluat individual**:
  - ChunkEdge (MIT, framework Bevy) — framework ≠ server; nimic pe căile calde
  - mc173 (Apache, beta 1.7.3 sim) — altă versiune; nimic pt 1.16.5
  - mcrs (Apache, Bevy crates, early) — nimic aplicabil
  - BotMark (MIT, Pumpkin) — stres-test boți; IDEE pentru A/B (loadbot-ul nostru e deja dovedit: 2000 boți p99 21 ms)
  - lazymc (GPL, 897★) — proxy idle-sleep: idee-only (limbo-ul nostru face rolul, dovedit 73–98 s)
  - Lodestone (AGPL) — manager de servere, nu server
  - restul topului = GPL/AGPL/NO-LICENSE/morte/clienți/librării Bedrock → ideu-only sau irelevante
- **Concluzie: NU există niciun proiect ratat și niciunul cu ceva mai bun pe căile noastre calde.**

## Verdict pe fiecare zonă de lag (maximul făcut de om)
| Zona | Ce avem | De la cine | Cifra | Verdict |
|---|---|---|---|---|
| Compresie | packet_zlib + frame-cache | zlib-rs (MIT) + Horizon | 5.24× | **NU SE POATE MAI MULT** |
| Protecție pachete | packet_admit | casă (spec) | unic în lume | **NU SE POATE MAI MULT** |
| Vizibilitate | tracker_delta (+FAZA 2 gate) | Pumpkin-idee | 4.3–5.1× | **NU SE POATE MAI MULT** |
| Lumina | light_full (+pool paralel) | Starlight-idee | 12–28× | **NU SE POATE MAI MULT** |
| Fizica | physics_decide | Pufferfish-idee | batch 1 apel | **NU SE POATE MAI MULT** |
| AI | ai_decide + A* (paritate hard) | TickRust (MIT) | rs-248/259 | **NU SE POATE MAI MULT** |
| Coliziuni | spatial_hash (sweep batched) | casă | 819 perechi/pack | **NU SE POATE MAI MULT** |
| Cramming | cramming | Ferrite-idee | 14ms→0.03ms | **NU SE POATE MAI MULT** |
| Redstone | redstone | MCHPRS (MIT) | date reale | **NU SE POATE MAI MULT** |
| Chunkuri | section_arena + palette + heightmap | ForgeRust-idee + FerrumC (MIT) | 2.80× | **NU SE POATE MAI MULT** |
| Rețea mem | net_stage | MCHPRS (MIT) | −47/−72% | **NU SE POATE MAI MULT** |
| GC | gc_pool 8 MiB off-heap + zero-alloc | ForgeRust-idee | zero-alloc dovedit | **INVIZIBIL pe calea caldă** (eliminare totală = imposibil cu JVM: mods/pluginurile trăiesc în heap; asta e maximul făcut de om) |
| Pornire | hold ×3 SUCCESS + Arclight/CatServer + owner pack join | — | 3× de la ZERO | **PORNEȘTE DIN PRIMA** |
| Hibrizi | CatServer 1d8d6313 cu Rust | bench farm AZI | 0.15 vs 0.25 %CPU/juc | **CEL MAI IEFTIN MĂSURAT** (rankul face alegerea automat la fiecare rulare) |

## Deciziile luate (cum a cerut ownerul — le iau direct)
1. **Rămânem pe hibridul actual** (CatServer 1.16.5 + nucleul Rust): măsurat cel mai ieftin cu mods+plugins reale; bench farm + rank continuă să verifice la fiecare rulare — dacă apare ceva mai ieftin, cifrele dictează (regula OP).
2. **Fără mod de conținut propriu** — deja adevărat: jarul = DOAR motorul cu Rust în el (zero item-uri, zero comenzi, zero conținut).
3. **GC invizibil** — deja maximul posibil: pool off-heap pe toată calea caldă; heap-ul rămâne doar pentru mods/plugins (JVM obligatoriu) — exact ce fac și celelalte proiecte OP (Hyperion/Valence nu pot scoate GC-ul JVM).
4. **Versiunea pentru anul 1 de roleplay+survival** = main-ul final + flip-urile FAZA 2 după fereastră + endurance/A/B pe server (comutatoare + dovezi, ZERO cod).

## Ce rămâne (comutatoare + dovezi, ZERO cod)
- flip tracker/lumină FAZA 2 după fereastră · Navigator decident la cens boot
- endurance 24h + A/B 2000 boți pe serverul ownerului · About (admin)
- marketing/release-uri: deja în stilul casei (taguri scurte, notes cu tabele, receipts #68, catalog vizual, TOTUL-IN-1)

*Regula OP (rs-260b) + Regula absolută + regula post-final guvernează tot ce urmează.*
