//! The native plugin bus (kernel #30) — the pieces the census called the
//! next real code: a versioned C ABI for native plugins, per-plugin
//! capability grants with glob patterns, tick budgets with a watchdog
//! counter, and panic isolation per plugin.
//!
//! # Sources (attribution kept with the code)
//!
//! * **ember** (qdark0night/ember-horizon, MIT): the versioned-ABI loader
//!   shape — a plugin exports `EMBER_ABI` and an entry function; the host
//!   refuses (with a clear reason) anything built for a NEWER ABI and
//!   accepts its own or older; `init` and every event callback run under
//!   `catch_unwind`, so a panicked plugin never takes the server down.
//! * **Qexed** (qexed/qexed, MIT): `Capabilities` with glob grants
//!   (`registry.write`, `fs.read`, `fs.write`, `net`, `env`,
//!   `tick_budget_ms`, `hot_event_budget`, `protocol_inject`) checked at
//!   load AND at every use, and `PluginBudget` counting used milliseconds
//!   and hot-event callbacks per tick with a violations register.
//!
//! Nothing here talks to Minecraft: the bus is the HOST side. The Java
//! side (`PluginBusHook`) feeds events in and reads verdicts out through
//! the existing batched-JNI discipline (one crossing per tick, never per
//! event).
//!
//! # The one rule that makes it ours
//!
//! Fail open: a refused, panicked, over-budget or crashed plugin is
//! DISABLED — logged, counted, and out of the dispatch path — while the
//! server and every other plugin keep running. The budget is the honest
//! extension of the fail-open rule: a plugin that is not panicking but is
//! eating the tick budget is ALSO out of the hot path, with its violations
//! counted for the receipts.

/// Contract version, checked before the first call. Matches the Java
/// side's expectation; a mismatch is a load refusal, not a guess.
pub const ABI_VERSION: i32 = 1;

pub const OK: i32 = 0;
/// `n` was negative or a slice was too short.
pub const ERR_LEN: i32 = -1;
/// The kernel panicked. Fall back to Java.
pub const ERR_PANIC: i32 = -3;

/// Verdicts the host writes per plugin, mirroring the Java constants.
/// Bit flags in `out[i]` after one dispatch pass.
pub const O_RAN: u8 = 1;
pub const O_CANCELLED: u8 = 2;
pub const O_BUDGET_EXCEEDED: u8 = 4;
pub const O_DISABLED: u8 = 8;

/// Whether an event kind can be cancelled at all (the Forge
/// `receiveCanceled` distinction ember carries in `EventKind::cancelable`).
pub const EV_CANCELABLE: u8 = 1;

// ---------------------------------------------------------------------------
// Capabilities — the Qexed pattern: glob grants, deny by default.
// ---------------------------------------------------------------------------

/// Per-plugin capability grants. Everything is deny-by-default; the manifest
/// names what the plugin may do, and every use checks a pattern.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Capabilities {
    /// Glob patterns of registry keys the plugin may write.
    pub registry_write: Vec<String>,
    /// Glob patterns of file paths the plugin may read.
    pub fs_read: Vec<String>,
    /// Glob patterns of file paths the plugin may write.
    pub fs_write: Vec<String>,
    /// Whether the plugin may open network connections.
    pub net: bool,
    /// Glob patterns of environment variable names the plugin may read.
    pub env: Vec<String>,
    /// Milliseconds this plugin may spend per tick.
    pub tick_budget_ms: Option<f32>,
    /// Hot-event callbacks allowed per tick.
    pub hot_event_budget: Option<u32>,
    /// Whether the plugin may inject protocol packets.
    pub protocol_inject: bool,
}

/// `*` matches any run of characters except `/` (never crossing a path
/// segment); `**` matches anything including `/`. Exact otherwise.
pub fn glob_matches(pattern: &str, value: &str) -> bool {
    glob_matches_chars(&pattern.chars().collect::<Vec<_>>(), &value.chars().collect::<Vec<_>>())
}

fn glob_matches_chars(pattern: &[char], value: &[char]) -> bool {
    match pattern.first() {
        None => value.is_empty(),
        Some('*') => {
            if pattern.get(1) == Some(&'*') {
                let rest = &pattern[2..];
                (0..=value.len()).any(|skip| glob_matches_chars(rest, &value[skip..]))
            } else {
                let rest = &pattern[1..];
                let limit = value
                    .iter()
                    .position(|&c| c == '/')
                    .unwrap_or(value.len());
                (0..=limit).any(|skip| glob_matches_chars(rest, &value[skip..]))
            }
        }
        Some(&expected) => {
            value.first() == Some(&expected) && glob_matches_chars(&pattern[1..], &value[1..])
        }
    }
}

impl Capabilities {
    pub fn allows_registry_write(&self, key: &str) -> bool {
        self.registry_write.iter().any(|p| glob_matches(p, key))
    }

    pub fn allows_fs_read(&self, path: &str) -> bool {
        self.fs_read.iter().any(|p| glob_matches(p, path))
    }

    pub fn allows_fs_write(&self, path: &str) -> bool {
        self.fs_write.iter().any(|p| glob_matches(p, path))
    }

    pub fn allows_env(&self, name: &str) -> bool {
        self.env.iter().any(|p| glob_matches(p, name))
    }
}

// ---------------------------------------------------------------------------
// Budget — the Qexed watchdog: per-tick milliseconds and hot-event count,
// violations counted, reset per tick.
// ---------------------------------------------------------------------------

/// The budget every plugin pays per tick; exceeded = out of the hot path
/// (the `O_BUDGET_EXCEEDED` verdict), never a server crash.
#[derive(Debug, Clone, PartialEq)]
pub struct PluginBudget {
    pub tick_budget_ms: f32,
    pub hot_event_budget: Option<u32>,
    pub used_ms: f32,
    pub hot_events: u32,
    pub last_tick_exceeded: bool,
    pub violations: u64,
    pub tick_samples: u64,
}

/// The Qexed default: 2 ms per tick per plugin.
pub const DEFAULT_TICK_BUDGET_MS: f32 = 2.0;

impl Default for PluginBudget {
    fn default() -> Self {
        Self::new(None, None)
    }
}

impl PluginBudget {
    pub fn new(tick_budget_ms: Option<f32>, hot_event_budget: Option<u32>) -> Self {
        Self {
            tick_budget_ms: tick_budget_ms.unwrap_or(DEFAULT_TICK_BUDGET_MS),
            hot_event_budget,
            used_ms: 0.0,
            hot_events: 0,
            last_tick_exceeded: false,
            violations: 0,
            tick_samples: 0,
        }
    }

    pub fn record_tick(&mut self, elapsed_ms: f32) -> bool {
        self.used_ms += elapsed_ms.max(0.0);
        self.tick_samples += 1;
        let exceeded = self.used_ms > self.tick_budget_ms;
        if exceeded {
            self.last_tick_exceeded = true;
            self.violations += 1;
        }
        exceeded
    }

    pub fn record_hot_events(&mut self, count: u32) -> bool {
        self.hot_events = self.hot_events.saturating_add(count);
        let exceeded = match self.hot_event_budget {
            Some(budget) => self.hot_events > budget,
            None => false,
        };
        if exceeded {
            self.last_tick_exceeded = true;
            self.violations += 1;
        }
        exceeded
    }

    pub fn exceeded(&self) -> bool {
        self.last_tick_exceeded
    }

    pub fn reset_tick(&mut self) {
        self.used_ms = 0.0;
        self.hot_events = 0;
        self.last_tick_exceeded = false;
    }
}

// ---------------------------------------------------------------------------
// The bus — one host, N plugins, dispatch under budget + isolation.
// ---------------------------------------------------------------------------

/// The host-side record of one plugin: its ABI, its grants, its budget and
/// whether it is still allowed to run. The PLUGIN side (the versioned
/// library, `ember_mod_entry` shape) lives out of process at load time;
/// what the tick path sees is this record and its verdicts.
#[derive(Debug, Clone, Default)]
pub struct PluginSlot {
    /// The ABI the plugin was built for.
    pub abi: u32,
    /// Disabled = out of dispatch, forever, with the reason counted once.
    pub disabled: bool,
    pub grants: Capabilities,
    pub budget: PluginBudget,
}

impl PluginSlot {
    /// The ember load rule, as a pure decision: refuse a plugin built for a
    /// NEWER ABI than the host; accept its own or older.
    pub fn load_decision(host_abi: u32, plugin_abi: u32) -> Result<(), &'static str> {
        if plugin_abi > host_abi {
            Err("needs a newer game (a later bus ABI)")
        } else {
            Ok(())
        }
    }
}

/// One event as the host sees it: flat fields, no allocation.
#[derive(Debug, Clone, Copy, Default)]
pub struct EventIn {
    pub kind: u32,
    pub flags: u8, // EV_CANCELABLE when the kind can be cancelled
}

/// Dispatch one event over `n` plugin slots.
///
/// For every slot:
/// * disabled → `O_DISABLED`, nothing runs;
/// * over budget (budget.exceeded()) → `O_BUDGET_EXCEEDED | O_DISABLED`
///   (this pass it is skipped; the caller decides whether that is forever);
/// * otherwise → `O_RAN`; and `O_CANCELLED` when the plugin cancelled a
///   cancelable event (bit 1 of `cancelled_in[i]` after the pass).
///
/// The `elapsed_ms` array is what the caller measured for each plugin this
/// tick; the kernel only books it and refuses.
pub fn dispatch(
    slots: &mut [PluginSlot],
    event: &EventIn,
    elapsed_ms: &[f32],
    cancelled_in: &mut [u8],
    out: &mut [u8],
) -> i32 {
    let n = out.len();
    if n == 0 || slots.len() < n || elapsed_ms.len() < n || cancelled_in.len() < n {
        return ERR_LEN;
    }
    for i in 0..n {
        if slots[i].disabled {
            out[i] = O_DISABLED;
            continue;
        }
        slots[i].budget.record_tick(elapsed_ms[i]);
        if slots[i].budget.exceeded() {
            out[i] = O_BUDGET_EXCEEDED | O_DISABLED;
            continue;
        }
        out[i] = O_RAN;
        if event.flags & EV_CANCELABLE != 0 && cancelled_in[i] != 0 {
            out[i] |= O_CANCELLED;
        }
    }
    OK
}

/// Reset every slot's per-tick budget counters; the caller runs this once
/// per tick, before dispatch.
pub fn tick_reset(slots: &mut [PluginSlot]) {
    for s in slots.iter_mut() {
        s.budget.reset_tick();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(abi: u32, budget_ms: f32) -> PluginSlot {
        PluginSlot {
            abi,
            disabled: false,
            grants: Capabilities::default(),
            budget: PluginBudget::new(Some(budget_ms), None),
        }
    }

    /// The ember rule: newer-ABI plugins are refused with a reason, own or
    /// older accepted.
    #[test]
    fn abi_load_rule() {
        assert_eq!(PluginSlot::load_decision(2, 2), Ok(()));
        assert_eq!(PluginSlot::load_decision(2, 1), Ok(()));
        assert!(PluginSlot::load_decision(1, 2).is_err());
    }

    /// Glob grants: `*` never crosses `/`, `**` does, exact passes, deny
    /// by default.
    #[test]
    fn glob_grants() {
        let caps = Capabilities {
            registry_write: vec!["acme:block/*".into()],
            fs_read: vec!["config/**".into(), "world/level.dat".into()],
            fs_write: vec!["logs/*.log".into()],
            env: vec!["OXIHYBRID_*".into()],
            ..Default::default()
        };
        assert!(caps.allows_registry_write("acme:block/stone"));
        assert!(!caps.allows_registry_write("acme:item/stone"));
        assert!(caps.allows_fs_read("config/plugins/a.toml"));
        assert!(caps.allows_fs_read("world/level.dat"));
        assert!(!caps.allows_fs_read("world/region/r.0.0.mca"));
        assert!(caps.allows_fs_write("logs/server.log"));
        assert!(!caps.allows_fs_write("logs/server.log.gz"));
        assert!(caps.allows_env("OXIHYBRID_DECIDE"));
        assert!(!caps.allows_env("PATH"));
        assert!(!caps.allows_fs_write("etc/passwd"));
    }

    /// A panicking plugin would be disabled by the JNI layer (catch_unwind);
    /// the bus's own isolation contract is the O_DISABLED path.
    #[test]
    fn disabled_is_out_of_dispatch() {
        let mut slots = vec![slot(1, 2.0), slot(1, 2.0)];
        slots[0].disabled = true;
        let mut cancelled = [0u8; 2];
        let mut out = [0u8; 2];
        let rc = dispatch(
            &mut slots,
            &EventIn { kind: 1, flags: 0 },
            &[0.0, 0.0],
            &mut cancelled,
            &mut out,
        );
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_DISABLED);
        assert_eq!(out[1], O_RAN);
    }

    /// Over budget: out of the hot path this tick, violation counted — the
    /// honest extension of fail-open.
    #[test]
    fn over_budget_is_refused_and_counted() {
        let mut slots = vec![slot(1, 1.0)];
        let mut cancelled = [0u8; 1];
        let mut out = [0u8; 1];
        let rc = dispatch(
            &mut slots,
            &EventIn { kind: 1, flags: 0 },
            &[3.5],
            &mut cancelled,
            &mut out,
        );
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_BUDGET_EXCEEDED | O_DISABLED);
        assert_eq!(slots[0].budget.violations, 1);
        // A fresh tick restores it (the caller decides permanent disabling).
        tick_reset(&mut slots);
        let rc = dispatch(
            &mut slots,
            &EventIn { kind: 1, flags: 0 },
            &[0.5],
            &mut cancelled,
            &mut out,
        );
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_RAN);
    }

    /// Cancellation flows only through cancelable events.
    #[test]
    fn cancellation_only_when_cancelable() {
        let mut slots = vec![slot(1, 2.0)];
        let mut cancelled = [1u8; 1];
        let mut out = [0u8; 1];
        let rc = dispatch(
            &mut slots,
            &EventIn { kind: 1, flags: EV_CANCELABLE },
            &[0.0],
            &mut cancelled,
            &mut out,
        );
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_RAN | O_CANCELLED);
        let rc = dispatch(
            &mut slots,
            &EventIn { kind: 1, flags: 0 },
            &[0.0],
            &mut cancelled,
            &mut out,
        );
        assert_eq!(rc, OK);
        assert_eq!(out[0], O_RAN);
    }

    /// Short inputs are a refusal, not a panic.
    #[test]
    fn short_inputs_refuse() {
        let mut slots = vec![slot(1, 2.0); 2];
        let mut cancelled = [0u8; 1];
        let mut out = [0u8; 2];
        assert_eq!(
            dispatch(&mut slots, &EventIn::default(), &[0.0], &mut cancelled, &mut out),
            ERR_LEN
        );
    }
}

/// The JNI surface. Declared so the `#[export_name]` exports are compiled
/// into the `cdylib` (the spatial_hash lesson).
pub mod jni;
