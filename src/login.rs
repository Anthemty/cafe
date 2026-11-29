//! "Launch at Login" via a per-user LaunchAgent plist.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginState {
    Off,
    /// The login item starts this executable.
    On,
    /// The login item starts a different, still existing copy of cafe.
    OtherCopy,
}

/// `~/Library/LaunchAgents/dev.cafe.app.plist`.
fn agent_path() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library/LaunchAgents/dev.cafe.app.plist"))
}

pub fn state() -> LoginState {
    let (Some(path), Ok(exe)) = (agent_path(), std::env::current_exe()) else {
        return LoginState::Off;
    };
    match fs::read_to_string(path) {
        Ok(plist) => state_of(&plist, &exe),
        Err(_) => LoginState::Off,
    }
}

fn state_of(plist: &str, exe: &Path) -> LoginState {
    match program_path(plist) {
        Some(p) if Path::new(&p) == exe => LoginState::On,
        Some(p) if Path::new(&p).exists() => LoginState::OtherCopy,
        _ => LoginState::Off,
    }
}

/// Install (pointing at this executable) or remove the login item.
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    let path = agent_path().ok_or("cannot determine home directory")?;
    if !enabled {
        return match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("remove plist: {e}")),
        };
    }
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let exe = exe.to_str().ok_or("executable path is not valid UTF-8")?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create LaunchAgents dir: {e}"))?;
    }
    fs::write(&path, plist_for(exe)).map_err(|e| format!("write plist: {e}"))
}

fn plist_for(exe: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>dev.cafe.app</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>ProcessType</key>
    <string>Interactive</string>
</dict>
</plist>
"#,
        xml_escape(exe)
    )
}

fn program_path(plist: &str) -> Option<String> {
    let after = plist.split_once("<key>ProgramArguments</key>")?.1;
    let value = after.split_once("<string>")?.1;
    Some(xml_unescape(value.split_once("</string>")?.0))
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn xml_unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn special_characters_roundtrip_through_the_plist() {
        let exe = "/Apps/A&B <it's> \"x\"/cafe";
        let plist = plist_for(exe);
        assert!(plist.contains("A&amp;B &lt;it's&gt;"));
        assert_eq!(program_path(&plist).as_deref(), Some(exe));
        assert_eq!(state_of(&plist, Path::new(exe)), LoginState::On);
    }

    #[test]
    fn stale_and_foreign_paths() {
        let me = Path::new("/somewhere/cafe");
        assert_eq!(state_of(&plist_for("/deleted/cafe"), me), LoginState::Off);
        assert_eq!(state_of(&plist_for("/bin/sh"), me), LoginState::OtherCopy);
    }
}
