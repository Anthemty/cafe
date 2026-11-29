//! Which coding agents are running, read straight from the kernel (libproc +
//! `KERN_PROCARGS2`) so paths containing spaces and exact argv are preserved.

use std::ffi::c_void;

pub struct Agent {
    /// Executable / bundle name, matched case-insensitively. Also the id used
    /// in the config's `watch_agents`.
    pub id: &'static str,
    pub label: &'static str,
    /// Dot color (sRGB).
    pub color: (f64, f64, f64),
    /// npm package directory, for CLIs run as `node …/cli.js`.
    package: Option<&'static str>,
    /// Whether merely having the desktop app open arms auto mode. Only set for
    /// agents that ship no separate CLI session we could detect instead.
    desktop_arms: bool,
}

pub const AGENTS: &[Agent] = &[
    Agent {
        id: "claude",
        label: "Claude",
        color: (0.85, 0.47, 0.34),
        package: Some("/@anthropic-ai/claude-code/"),
        desktop_arms: false,
    },
    Agent {
        id: "codex",
        label: "Codex",
        color: (0.06, 0.64, 0.50),
        package: Some("/@openai/codex/"),
        desktop_arms: false,
    },
    Agent {
        id: "workbuddy",
        label: "WorkBuddy",
        color: (0.23, 0.51, 0.96),
        package: None,
        desktop_arms: true,
    },
    Agent {
        id: "zcode",
        label: "ZCode",
        color: (0.55, 0.36, 0.96),
        package: None,
        desktop_arms: true,
    },
    Agent {
        id: "opencode",
        label: "OpenCode",
        color: (0.96, 0.62, 0.04),
        package: Some("/opencode-ai/"),
        desktop_arms: false,
    },
];

/// Ordered so that the strongest sighting of an agent wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Presence {
    Offline,
    /// Desktop app or its background service.
    App,
    /// A command-line / working session.
    Session,
}

/// Subcommands that mean "long-lived service", not "doing a task".
const SERVICE_ARGS: &[&str] = &["app-server", "mcp-server"];

/// Classify one process against one agent.
fn classify(agent: &Agent, path: &str, argv: &[String]) -> Presence {
    if is_main_executable_of_app(path, agent.id) {
        return Presence::App;
    }
    let named = |p: &str| basename(p).eq_ignore_ascii_case(agent.id);
    let matched =
        named(path) || argv.first().is_some_and(|a| named(a)) || script_matches(agent, path, argv);
    if !matched {
        Presence::Offline
    } else if inside_installed_app(path) || argv.iter().any(|a| SERVICE_ARGS.contains(&a.as_str()))
    {
        Presence::App
    } else {
        Presence::Session
    }
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn inside_installed_app(path: &str) -> bool {
    let installed = path.starts_with("/Applications/")
        || (path.starts_with("/Users/") && path.split('/').nth(3) == Some("Applications"));
    installed && path.contains(".app/Contents/")
}

/// `…/Applications/<Name>.app/Contents/MacOS/<anything>` — Electron apps often
/// name their main binary just "Electron".
fn is_main_executable_of_app(path: &str, name: &str) -> bool {
    if !inside_installed_app(path) {
        return false;
    }
    let Some((bundle, rest)) = path.split_once(".app/Contents/MacOS/") else {
        return false;
    };
    !bundle.contains(".app/") && !rest.contains('/') && basename(bundle).eq_ignore_ascii_case(name)
}

fn script_matches(agent: &Agent, path: &str, argv: &[String]) -> bool {
    let runtime = argv.first().map(|a| basename(a)).unwrap_or("");
    let is_runtime = |n: &str| matches!(n, "node" | "bun" | "deno");
    if !is_runtime(runtime) && !is_runtime(basename(path)) {
        return false;
    }
    let Some(script) = argv.iter().skip(1).find(|a| !a.starts_with('-')) else {
        return false;
    };
    let file = basename(script);
    let stem = [".js", ".cjs", ".mjs"]
        .iter()
        .find_map(|ext| file.strip_suffix(ext))
        .unwrap_or(file);
    stem.eq_ignore_ascii_case(agent.id) || agent.package.is_some_and(|p| script.contains(p))
}

/// Presence of every entry of [`AGENTS`] given `(path, argv)` process rows.
fn presence_of(processes: &[(String, Vec<String>)]) -> Vec<Presence> {
    AGENTS
        .iter()
        .map(|agent| {
            processes
                .iter()
                .map(|(path, argv)| classify(agent, path, argv))
                .max()
                .unwrap_or(Presence::Offline)
        })
        .collect()
}

/// Whether this sighting should arm auto mode, honouring the user's watch list.
pub fn arms(agent: &Agent, presence: Presence, watched: &[String]) -> bool {
    watched.iter().any(|w| w.eq_ignore_ascii_case(agent.id))
        && match presence {
            Presence::Session => true,
            Presence::App => agent.desktop_arms,
            Presence::Offline => false,
        }
}

/// Whether auto mode should be armed.
pub fn any_active(presence: &[Presence], watched: &[String]) -> bool {
    AGENTS
        .iter()
        .zip(presence)
        .any(|(agent, &p)| arms(agent, p, watched))
}

/// Scan the process table.
pub fn detect() -> Vec<Presence> {
    presence_of(&processes())
}

fn processes() -> Vec<(String, Vec<String>)> {
    let mut args_buf = vec![0u8; arg_max()];
    list_pids()
        .into_iter()
        .filter_map(|pid| {
            let path = pid_path(pid)?;
            // Other users' processes refuse argv; the path alone still counts.
            let argv = pid_argv(pid, &mut args_buf).unwrap_or_default();
            Some((path, argv))
        })
        .collect()
}

fn list_pids() -> Vec<libc::pid_t> {
    // SAFETY: a null buffer asks for the current process count.
    let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    if count <= 0 {
        return Vec::new();
    }
    // Headroom for processes born between the two calls.
    let mut pids = vec![0 as libc::pid_t; count as usize + 64];
    let bytes = std::mem::size_of_val(pids.as_slice()) as libc::c_int;
    // SAFETY: `pids` is writable for exactly `bytes` bytes.
    let filled = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast::<c_void>(), bytes) };
    pids.truncate(filled.max(0) as usize);
    pids
}

fn pid_path(pid: libc::pid_t) -> Option<String> {
    let mut buf = [0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: `buf` is writable for the length passed.
    let len = unsafe { libc::proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    (len > 0).then(|| String::from_utf8_lossy(&buf[..len as usize]).into_owned())
}

fn arg_max() -> usize {
    let mut mib = [libc::CTL_KERN, libc::KERN_ARGMAX];
    let mut value: libc::c_int = 0;
    let mut size = std::mem::size_of_val(&value);
    // SAFETY: `value` and `size` describe a valid c_int out-buffer.
    let rc = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            2,
            (&mut value as *mut libc::c_int).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc == 0 && value > 0 {
        value as usize
    } else {
        256 * 1024
    }
}

fn pid_argv(pid: libc::pid_t, buf: &mut [u8]) -> Option<Vec<String>> {
    let mut mib = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    let mut size = buf.len();
    // SAFETY: `buf` is writable for `size` bytes; the kernel updates `size`.
    let rc = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            3,
            buf.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc != 0 {
        return None;
    }
    parse_procargs(&buf[..size])
}

/// Layout: `argc: i32`, exec path, NUL padding, then `argc` NUL-terminated args
/// (followed by the environment, which we never read).
fn parse_procargs(raw: &[u8]) -> Option<Vec<String>> {
    let argc = i32::from_ne_bytes(raw.get(..4)?.try_into().ok()?);
    let rest = &raw[4..];
    let exec_end = rest.iter().position(|&b| b == 0)?;
    let rest = &rest[exec_end..];
    let start = rest.iter().position(|&b| b != 0)?;
    Some(
        rest[start..]
            .split(|&b| b == 0)
            .take(argc.max(0) as usize)
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(path: &str, argv: &[&str]) -> Vec<Presence> {
        let argv = argv.iter().map(|s| s.to_string()).collect();
        presence_of(&[(path.to_string(), argv)])
    }

    fn of(id: &str, p: &[Presence]) -> Presence {
        p[AGENTS.iter().position(|a| a.id == id).unwrap()]
    }

    #[test]
    fn desktop_apps_are_not_sessions() {
        let p = one("/Applications/Claude.app/Contents/MacOS/Claude", &[]);
        assert_eq!(of("claude", &p), Presence::App);
        let p = one("/Applications/WorkBuddy.app/Contents/MacOS/Electron", &[]);
        assert_eq!(of("workbuddy", &p), Presence::App);
        let p = one(
            "/Applications/ChatGPT.app/Contents/Resources/codex-cli/CodexCLI.app/Contents/MacOS/codex",
            &["codex", "app-server"],
        );
        assert_eq!(of("codex", &p), Presence::App);
        let p = one("/Users/x/Applications/ZCode.app/Contents/MacOS/ZCode", &[]);
        assert_eq!(of("zcode", &p), Presence::App);
    }

    #[test]
    fn cli_sessions_are_detected() {
        // Native Claude install: the executable is named after the version.
        let p = one("/Users/x/.local/share/claude/versions/2.1.332", &["claude"]);
        assert_eq!(of("claude", &p), Presence::Session);
        // Claude Code spawned by the desktop app lives outside /Applications.
        let p = one(
            "/Users/x/Library/Application Support/Claude/claude-code/2/a/claude.app/Contents/MacOS/claude",
            &["claude", "--output-format"],
        );
        assert_eq!(of("claude", &p), Presence::Session);
        let p = one("/Users/x/.opencode/bin/opencode", &["opencode"]);
        assert_eq!(of("opencode", &p), Presence::Session);
        let p = one(
            "/opt/homebrew/bin/node",
            &[
                "node",
                "/opt/homebrew/lib/node_modules/@openai/codex/bin/codex.js",
            ],
        );
        assert_eq!(of("codex", &p), Presence::Session);
    }

    #[test]
    fn standalone_service_does_not_count_as_a_session() {
        let p = one("/usr/local/bin/codex", &["codex", "app-server"]);
        assert_eq!(of("codex", &p), Presence::App);
    }

    #[test]
    fn spaced_paths_helpers_and_arguments_do_not_match() {
        for (path, argv) in [
            (
                "/Applications/ChatGPT.app/Contents/Frameworks/Codex Framework.framework/Helpers/Renderer",
                &[][..],
            ),
            (
                "/Applications/Claude.app/Contents/Frameworks/Claude Helper.app/Contents/MacOS/Claude Helper",
                &[],
            ),
            ("/usr/bin/vim", &["vim", "zcode"]),
            ("/bin/zsh", &["zsh", "-c", "for a in claude codex workbuddy"]),
            ("/usr/local/bin/codex-code-mode-host", &["codex-code-mode-host"]),
            ("/usr/local/bin/node", &["node", "server.js", "claude"]),
        ] {
            assert!(
                one(path, argv).iter().all(|&p| p == Presence::Offline),
                "false positive for {path} {argv:?}"
            );
        }
    }

    #[test]
    fn auto_mode_arming_policy() {
        let all: Vec<String> = AGENTS.iter().map(|a| a.id.to_string()).collect();
        let claude_app = one("/Applications/Claude.app/Contents/MacOS/Claude", &[]);
        assert!(!any_active(&claude_app, &all));
        let workbuddy = one("/Applications/WorkBuddy.app/Contents/MacOS/Electron", &[]);
        assert!(any_active(&workbuddy, &all));
        let cli = one("/usr/local/bin/claude", &["claude"]);
        assert!(any_active(&cli, &all));
        assert!(!any_active(&cli, &["codex".to_string()]));
    }

    #[test]
    fn procargs_layout_is_parsed() {
        let mut raw = 2i32.to_ne_bytes().to_vec();
        raw.extend_from_slice(b"/bin/x\0\0\0x\0--flag\0HOME=/nope\0");
        assert_eq!(parse_procargs(&raw).unwrap(), ["x", "--flag"]);
        assert_eq!(parse_procargs(&[1, 0]), None);
    }

    #[test]
    fn live_scan_sees_this_test_process() {
        let me = std::env::current_exe().unwrap();
        let name = me.file_name().unwrap().to_string_lossy().into_owned();
        assert!(processes()
            .iter()
            .any(|(p, argv)| p.ends_with(&name) && !argv.is_empty()));
        assert_eq!(detect().len(), AGENTS.len());
    }
}
