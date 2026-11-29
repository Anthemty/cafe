//! Modes, localized strings and on-disk persistence.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::agents::AGENTS;

/// UI language. First launch follows the system; a menu toggle persists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lang {
    #[default]
    En,
    Zh,
}

/// Fixed UI strings.
#[derive(Debug, Clone, Copy)]
pub enum Text {
    LaunchAtLogin,
    AutoWatch,
    Custom,
    Quit,
    AppOnly,
    CustomTitle,
    CustomInfo,
    CustomInvalid,
    CustomPlaceholder,
    Start,
    Cancel,
    NoticeTimerEnded,
    NoticeLowBattery,
    NoticeChildDied,
    SpawnFailed,
    LoginFailed,
    HotkeyFailed,
}

impl Lang {
    /// Cycle for the menu toggle: En → Zh → En.
    pub fn next(self) -> Lang {
        match self {
            Lang::En => Lang::Zh,
            Lang::Zh => Lang::En,
        }
    }

    /// Map a system language tag such as `zh-Hans-CN`.
    pub fn from_locale(tag: &str) -> Lang {
        if tag.to_ascii_lowercase().starts_with("zh") {
            Lang::Zh
        } else {
            Lang::En
        }
    }

    /// Label shown on the Language menu item (always names the OTHER language).
    pub fn toggle_label(self) -> &'static str {
        match self {
            Lang::En => "语言:中文",
            Lang::Zh => "Language: English",
        }
    }

    pub fn text(self, key: Text) -> &'static str {
        let (en, zh) = match key {
            Text::LaunchAtLogin => ("Launch at Login", "登录时启动"),
            Text::AutoWatch => ("Auto: Watch Agents", "自动:监测 Agent"),
            Text::Custom => ("Custom…", "自定义…"),
            Text::Quit => ("Quit cafe", "退出 cafe"),
            Text::AppOnly => ("(app only)", "(仅应用)"),
            Text::CustomTitle => ("Custom timed session", "自定义定时"),
            Text::CustomInfo => (
                "Keep awake for how many minutes? (1–1440)",
                "保持唤醒多少分钟?(1–1440)",
            ),
            Text::CustomInvalid => (
                "Please enter a whole number from 1 to 1440.",
                "请输入 1 到 1440 之间的整数。",
            ),
            Text::CustomPlaceholder => ("e.g. 45", "例如 45"),
            Text::Start => ("Start", "开始"),
            Text::Cancel => ("Cancel", "取消"),
            Text::NoticeTimerEnded => (
                "Timed session ended. Your Mac can sleep again.",
                "定时结束,Mac 已恢复正常休眠。",
            ),
            Text::NoticeLowBattery => (
                "Low battery: sleep prevention turned off.",
                "电量过低,已关闭防休眠。",
            ),
            Text::NoticeChildDied => (
                "caffeinate stopped unexpectedly: sleep prevention is off.",
                "caffeinate 意外退出,防休眠已关闭。",
            ),
            Text::SpawnFailed => ("Could not start caffeinate", "无法启动 caffeinate"),
            Text::LoginFailed => ("Could not change login item", "无法修改登录启动项"),
            Text::HotkeyFailed => ("Global hotkey unavailable", "全局热键不可用"),
        };
        match self {
            Lang::En => en,
            Lang::Zh => zh,
        }
    }
}

/// Which level of sleep prevention is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// No sleep prevention. `caffeinate` is not running.
    #[default]
    Off,
    /// Prevent idle system sleep only. Display may dim. `caffeinate -i`.
    IdleOnly,
    /// Prevent idle system sleep and keep the display awake. `caffeinate -di`.
    IdleAndDisplay,
}

impl Mode {
    /// All modes in menu order.
    pub const ALL: [Mode; 3] = [Mode::Off, Mode::IdleOnly, Mode::IdleAndDisplay];

    /// Human-readable label for the menu.
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Mode::Off, Lang::En) => "Off",
            (Mode::Off, Lang::Zh) => "关闭",
            (Mode::IdleOnly, Lang::En) => "Idle Only",
            (Mode::IdleOnly, Lang::Zh) => "仅防休眠",
            (Mode::IdleAndDisplay, Lang::En) => "Idle + Display",
            (Mode::IdleAndDisplay, Lang::Zh) => "防休眠 + 常亮",
        }
    }

    /// Short tooltip describing the effect.
    pub fn tooltip(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Mode::Off, Lang::En) => "Sleep prevention off",
            (Mode::Off, Lang::Zh) => "未开启防休眠",
            (Mode::IdleOnly, Lang::En) => "Preventing idle sleep (display may dim)",
            (Mode::IdleOnly, Lang::Zh) => "防止系统休眠(屏幕可能变暗)",
            (Mode::IdleAndDisplay, Lang::En) => "Preventing idle sleep and keeping display on",
            (Mode::IdleAndDisplay, Lang::Zh) => "防止系统休眠且屏幕常亮",
        }
    }

    /// Command-line arguments to pass to `caffeinate`, or `None` when off.
    pub fn caffeinate_args(self) -> Option<&'static [&'static str]> {
        match self {
            Mode::Off => None,
            Mode::IdleOnly => Some(&["-i"]),
            Mode::IdleAndDisplay => Some(&["-di"]),
        }
    }

    /// Next mode in the global-hotkey cycle: Off → IdleOnly → IdleAndDisplay.
    pub fn next_in_cycle(self) -> Mode {
        match self {
            Mode::Off => Mode::IdleOnly,
            Mode::IdleOnly => Mode::IdleAndDisplay,
            Mode::IdleAndDisplay => Mode::Off,
        }
    }
}

/// On-disk config, `~/Library/Application Support/cafe/config.json`. Missing
/// keys take their defaults so older files stay valid. The last three keys are
/// edited by hand and read at launch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Last manually armed mode; the default for timers started from Off.
    /// The app itself always launches in Off.
    pub last_mode: Mode,
    /// Whether the "Auto: watch agents" toggle is on.
    pub auto_watch: bool,
    /// UI language.
    pub lang: Lang,
    /// Disarm when on battery at or below this percentage. 0 disables.
    pub low_battery_percent: u8,
    /// Global hotkey, e.g. `ctrl+alt+KeyC`. Empty disables.
    pub hotkey: String,
    /// Agent ids that arm auto mode.
    pub watch_agents: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            last_mode: Mode::Off,
            auto_watch: false,
            lang: Lang::En,
            low_battery_percent: 20,
            hotkey: "ctrl+alt+KeyC".to_string(),
            watch_agents: AGENTS.iter().map(|a| a.id.to_string()).collect(),
        }
    }
}

/// Timer preset durations in minutes.
pub const TIMER_PRESETS: &[u64] = &[30, 60, 120];

/// Menu label for a timer preset in the given language.
pub fn timer_label(minutes: u64, lang: Lang) -> String {
    match (minutes, lang) {
        (60, Lang::En) => "1 Hour".into(),
        (60, Lang::Zh) => "1 小时".into(),
        (120, Lang::En) => "2 Hours".into(),
        (120, Lang::Zh) => "2 小时".into(),
        (other, Lang::En) => format!("{other} Minutes"),
        (other, Lang::Zh) => format!("{other} 分钟"),
    }
}

/// Countdown suffix for the status tooltip, e.g. "42 min left" / "剩余 42 分钟".
pub fn countdown_text(minutes_left: u64, lang: Lang) -> String {
    match lang {
        Lang::En => format!("{minutes_left} min left"),
        Lang::Zh => format!("剩余 {minutes_left} 分钟"),
    }
}

/// Compact clock for the menu bar / menu header: `m:ss` under an hour,
/// `h:mm:ss` above.
pub fn format_clock(total_secs: u64) -> String {
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Upper bound for custom timed sessions (24 h).
pub const TIMER_MAX_MINUTES: u64 = 1440;

/// Parse the custom-timer input: trimmed integer in `1..=TIMER_MAX_MINUTES`.
pub fn parse_custom_minutes(input: &str) -> Option<u64> {
    let n: u64 = input.trim().parse().ok()?;
    (1..=TIMER_MAX_MINUTES).contains(&n).then_some(n)
}

/// `~/Library/Application Support/cafe`.
fn support_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| {
        PathBuf::from(h)
            .join("Library")
            .join("Application Support")
            .join("cafe")
    })
}

fn config_path() -> Option<PathBuf> {
    support_dir().map(|d| d.join("config.json"))
}

/// Load the config. A missing file yields defaults in `system_lang`; a corrupt
/// one is moved aside to `config.json.bad` before falling back.
pub fn load_config(system_lang: Lang) -> Config {
    match config_path() {
        Some(path) => load_from(&path, system_lang),
        None => Config {
            lang: system_lang,
            ..Config::default()
        },
    }
}

fn load_from(path: &Path, system_lang: Lang) -> Config {
    let fallback = || Config {
        lang: system_lang,
        ..Config::default()
    };
    match fs::read_to_string(path) {
        Ok(s) => serde_json::from_str(&s).unwrap_or_else(|e| {
            eprintln!("cafe: unreadable config: {e}");
            let _ = fs::rename(path, path.with_extension("json.bad"));
            fallback()
        }),
        Err(_) => fallback(),
    }
}

/// Persist the menu-controlled settings, keeping whatever else is on disk so
/// hand edits made while cafe runs are not overwritten.
pub fn save_preferences(last_mode: Mode, auto_watch: bool, lang: Lang) -> io::Result<()> {
    let Some(path) = config_path() else {
        return Ok(());
    };
    let mut config = load_from(&path, lang);
    config.last_mode = last_mode;
    config.auto_watch = auto_watch;
    config.lang = lang;
    save_to(&path, &config)
}

fn save_to(path: &Path, config: &Config) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let s = serde_json::to_string_pretty(config).map_err(io::Error::other)?;
    // Write-then-rename so a crash never leaves a half-written config.
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, s)?;
    fs::rename(tmp, path)
}

/// Append to `panic.log`: a menu bar app has no visible stderr.
pub fn append_panic_log(message: &str) {
    let Some(dir) = support_dir() else {
        return;
    };
    let _ = fs::create_dir_all(&dir);
    use std::io::Write;
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("panic.log"))
    {
        let _ = writeln!(f, "[{}] {message}", local_timestamp());
    }
}

/// `YYYY-MM-DD HH:MM:SS` in local time.
fn local_timestamp() -> String {
    let mut buf = [0u8; 32];
    // SAFETY: `time` accepts null; `tm` is fully written by `localtime_r`
    // before use; `strftime` is bounded by `buf.len()`.
    let len = unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return now.to_string();
        }
        libc::strftime(
            buf.as_mut_ptr().cast(),
            buf.len(),
            c"%Y-%m-%d %H:%M:%S".as_ptr(),
            &tm,
        )
    };
    String::from_utf8_lossy(&buf[..len]).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_config(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cafe-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("config.json")
    }

    #[test]
    fn mode_labels_and_args_are_consistent() {
        assert_eq!(Mode::Off.caffeinate_args(), None);
        assert_eq!(Mode::IdleOnly.caffeinate_args(), Some(&["-i"][..]));
        assert_eq!(Mode::IdleAndDisplay.caffeinate_args(), Some(&["-di"][..]));
        for m in Mode::ALL {
            for lang in [Lang::En, Lang::Zh] {
                assert!(!m.label(lang).is_empty());
                assert!(!m.tooltip(lang).is_empty());
            }
        }
    }

    #[test]
    fn languages() {
        assert_eq!(Lang::En.next(), Lang::Zh);
        assert_eq!(Lang::Zh.next(), Lang::En);
        assert_eq!(Lang::from_locale("zh-Hans-CN"), Lang::Zh);
        assert_eq!(Lang::from_locale("ja-JP"), Lang::En);
        assert_eq!(Lang::Zh.text(Text::Cancel), "取消");
    }

    #[test]
    fn cycle_order_is_off_idle_display() {
        assert_eq!(Mode::Off.next_in_cycle(), Mode::IdleOnly);
        assert_eq!(Mode::IdleOnly.next_in_cycle(), Mode::IdleAndDisplay);
        assert_eq!(Mode::IdleAndDisplay.next_in_cycle(), Mode::Off);
    }

    #[test]
    fn config_roundtrips_through_disk() {
        let path = temp_config("roundtrip");
        let cfg = Config {
            last_mode: Mode::IdleAndDisplay,
            auto_watch: true,
            lang: Lang::Zh,
            low_battery_percent: 0,
            hotkey: String::new(),
            watch_agents: vec!["claude".into()],
        };
        save_to(&path, &cfg).unwrap();
        assert_eq!(load_from(&path, Lang::En), cfg);
        assert!(!path.with_extension("json.tmp").exists());
    }

    #[test]
    fn old_config_keeps_values_and_gains_defaults() {
        let cfg: Config =
            serde_json::from_str("{\"last_mode\":\"idle_only\",\"auto_watch\":true}").unwrap();
        assert_eq!(cfg.last_mode, Mode::IdleOnly);
        assert!(cfg.auto_watch);
        assert_eq!(cfg.low_battery_percent, 20);
        assert_eq!(cfg.watch_agents.len(), AGENTS.len());
    }

    #[test]
    fn missing_config_follows_system_language() {
        assert_eq!(load_from(&temp_config("missing"), Lang::Zh).lang, Lang::Zh);
    }

    #[test]
    fn corrupt_config_is_backed_up() {
        let path = temp_config("corrupt");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ not json").unwrap();
        assert_eq!(load_from(&path, Lang::En), Config::default());
        assert!(path.with_extension("json.bad").exists());
    }

    #[test]
    fn labels_and_countdown() {
        assert_eq!(timer_label(30, Lang::En), "30 Minutes");
        assert_eq!(timer_label(120, Lang::Zh), "2 小时");
        assert_eq!(countdown_text(42, Lang::En), "42 min left");
        assert_eq!(countdown_text(42, Lang::Zh), "剩余 42 分钟");
    }

    #[test]
    fn clock_formats_seconds_and_hours() {
        assert_eq!(format_clock(0), "0:00");
        assert_eq!(format_clock(59), "0:59");
        assert_eq!(format_clock(60), "1:00");
        assert_eq!(format_clock(12 * 60 + 34), "12:34");
        assert_eq!(format_clock(3600), "1:00:00");
        assert_eq!(format_clock(2 * 3600 + 5 * 60 + 9), "2:05:09");
    }

    #[test]
    fn custom_minutes_parse_bounds() {
        assert_eq!(parse_custom_minutes(" 45 "), Some(45));
        assert_eq!(parse_custom_minutes("1"), Some(1));
        assert_eq!(parse_custom_minutes("1440"), Some(1440));
        assert_eq!(parse_custom_minutes("1441"), None);
        assert_eq!(parse_custom_minutes("0"), None);
        assert_eq!(parse_custom_minutes("-5"), None);
        assert_eq!(parse_custom_minutes("abc"), None);
        assert_eq!(parse_custom_minutes(""), None);
    }

    #[test]
    fn timestamp_is_readable() {
        let t = local_timestamp();
        assert_eq!(t.len(), 19, "{t}");
    }
}
