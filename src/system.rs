//! Small macOS system queries: battery level, notifications, UI language.

use std::process::{Command, Stdio};

use objc2_foundation::NSLocale;

use crate::state::Lang;

/// Language of the user's first preferred system language.
pub fn system_lang() -> Lang {
    NSLocale::preferredLanguages()
        .firstObject()
        .map(|tag| Lang::from_locale(&tag.to_string()))
        .unwrap_or_default()
}

/// True when running on battery at or below `threshold` percent (0 disables).
pub fn battery_low(threshold: u8) -> bool {
    if threshold == 0 {
        return false;
    }
    Command::new("/usr/bin/pmset")
        .args(["-g", "batt"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|o| is_low(&String::from_utf8_lossy(&o.stdout), threshold))
}

fn is_low(pmset: &str, threshold: u8) -> bool {
    if !pmset.contains("'Battery Power'") {
        return false;
    }
    pmset
        .lines()
        .find(|l| l.contains("InternalBattery"))
        .and_then(|l| l.split_once('%'))
        .and_then(|(head, _)| head.split_whitespace().last()?.parse::<u8>().ok())
        .is_some_and(|percent| percent <= threshold)
}

/// Post a notification. Text travels as argv, never as script source.
pub fn notify(message: &str) {
    let child = Command::new("/usr/bin/osascript")
        .args([
            "-e",
            "on run argv",
            "-e",
            "display notification (item 1 of argv) with title \"cafe\"",
            "-e",
            "end run",
            message,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Ok(mut child) = child {
        // Reap off the main thread so no zombie is left behind.
        std::thread::spawn(move || child.wait());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(source: &str, percent: u8) -> String {
        format!(
            "Now drawing from '{source}'\n -InternalBattery-0 (id=123)\t{percent}%; discharging; 1:02 remaining present: true\n"
        )
    }

    #[test]
    fn low_only_on_battery_at_or_below_threshold() {
        assert!(is_low(&sample("Battery Power", 20), 20));
        assert!(is_low(&sample("Battery Power", 3), 20));
        assert!(!is_low(&sample("Battery Power", 21), 20));
        assert!(!is_low(&sample("AC Power", 3), 20));
        assert!(!is_low("Now drawing from 'AC Power'\n", 20));
        assert!(!is_low("", 20));
    }
}
