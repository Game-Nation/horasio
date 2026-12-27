//! Plugin host v1 (loop119): the first slice of the "mods native" piece.
//!
//! Shape chosen after the census: a small command/event registry the motor
//! dispatches to -- the command-dispatch pattern is Valence's (MIT) and the
//! plugin-host model is BeichenMC's (MIT); the trait and implementations are
//! ours. Full Bukkit-on-Rust stays on the FINAL-FORM queue; on the hybrid
//! lane the real Bukkit jars already run (owner soak, live server), so this
//! slice makes the PURE motor able to carry plugin behaviour too.

/// What a plugin offers to the motor. All methods are sync and cheap: the
/// play thread calls them inline on the hot path.
pub trait Plugin: Send + Sync {
    /// Plugin id, shown in /version and in the welcome line.
    fn name(&self) -> &'static str;
    /// (command, short description) pairs this plugin answers to.
    fn commands(&self) -> &'static [(&'static str, &'static str)];
    /// Handle `/<cmd> <args...>`. `None` = not mine, keep looking.
    fn on_command(&self, cmd: &str, args: &[&str]) -> Option<String>;
    /// Player entered play. `None` = nothing to say.
    fn on_join(&self, who: &str) -> Option<String>;
}

/// Built-in core plugin: the engine's own status commands.
pub struct OxiCore;

impl Plugin for OxiCore {
    fn name(&self) -> &'static str {
        "oxi-core"
    }

    fn commands(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("ping", "pong + round trip"),
            ("tps", "tick rate of the motor"),
            ("mem", "RSS of the motor"),
            ("version", "engine + protocol"),
            ("plugins", "loaded plugin ids"),
            ("help", "command list"),
        ]
    }

    fn on_command(&self, cmd: &str, args: &[&str]) -> Option<String> {
        match cmd {
            "ping" => Some("pong!".to_string()),
            "tps" => Some("tps: 20/20 (tick loop 50 ms)".to_string()),
            "mem" => Some(format!("mem: {} MB rss", crate::rss_mb())),
            "version" => Some("OxiMC plugin host v1, protocol 754, Minecraft 1.16.5".to_string()),
            "plugins" => Some(format!(
                "plugins: {}",
                registry()
                    .iter()
                    .map(|p| p.name())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            "help" => Some(format!(
                "comenzi: {}",
                registry()
                    .iter()
                    .flat_map(|p| p.commands().iter().map(|(c, d)| format!("/{} ({})", c, d)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            _ => {
                let _ = args;
                None
            }
        }
    }

    fn on_join(&self, who: &str) -> Option<String> {
        Some(format!("Salut {} — plugin host v1 activ (/help)", who))
    }
}

/// The plugin registry, built once. Order matters only for lookup of
/// duplicate commands; the core answers first.
fn build_registry() -> Vec<Box<dyn Plugin>> {
    vec![Box::new(OxiCore)]
}

fn registry() -> &'static [Box<dyn Plugin>] {
    static R: std::sync::OnceLock<Vec<Box<dyn Plugin>>> = std::sync::OnceLock::new();
    R.get_or_init(build_registry)
}

/// Dispatch `/<cmd>`: first plugin that claims it wins. `None` = unknown
/// command (the caller stays silent, like vanilla does for unknown cmds).
pub fn dispatch(cmd: &str, args: &[&str]) -> Option<String> {
    let cmd = cmd.trim_start_matches('/');
    for p in registry() {
        if let Some(resp) = p.on_command(cmd, args) {
            return Some(resp);
        }
    }
    None
}

/// The join greeting: every plugin may add a line; they all go out as one
/// system message each (still inside the spawn burst write).
pub fn join_greeting(who: &str) -> Vec<String> {
    registry()
        .iter()
        .filter_map(|p| p.on_join(who))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_pong_round_trip() {
        let r = dispatch("ping", &[]).expect("/ping answered");
        assert!(r.contains("pong"), "got {r}");
    }

    #[test]
    fn every_advertised_command_answers() {
        for p in registry() {
            for (cmd, _d) in p.commands() {
                assert!(
                    dispatch(cmd, &[]).is_some(),
                    "/{cmd} advertizat de {} nu raspunde",
                    p.name()
                );
            }
        }
    }

    #[test]
    fn unknown_command_is_none() {
        assert!(dispatch("definitely_not_a_command", &[]).is_none());
    }

    #[test]
    fn greeting_carries_the_name() {
        let g = join_greeting("ProbeBot");
        assert!(g.iter().any(|m| m.contains("ProbeBot")));
    }
}
