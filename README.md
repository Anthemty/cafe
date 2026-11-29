# cafe

English | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [Français](README.fr.md) | [Deutsch](README.de.md) | [Italiano](README.it.md) | [Português (BR)](README.pt-BR.md) | [Русский](README.ru.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org)
[![macOS](https://img.shields.io/badge/platform-macOS%2012%2B-blue.svg)](https://www.apple.com/macos)
[![Made with objc2](https://img.shields.io/badge/built%20with-objc2-9cf)](https://docs.rs/objc2)

> Keeps your Mac from dozing off — that's why it's called **cafe**. ☕

A tiny macOS menu bar keep-awake tool for agent coding sessions.

Tired of your Mac dozing off while a long-running coding agent does its thing?
**cafe** parks a coffee cup in your menu bar. Click it, pick a mode, and your
Mac stays awake until you switch it off. The icon's color tells you the state
at a glance — no more guessing whether `caffeinate` is still running.

Built in pure Rust on top of the system `caffeinate`, with **no web view** and
**no dependencies** beyond macOS itself — just a ~1 MB binary that lives in
your menu bar.

---

## Features

- **Three modes** (mutually exclusive, in the menu):
  | Mode | `caffeinate` flags | Icon color | Effect |
  |------|--------------------|------------|--------|
  | **Off** | — | gray outline | no sleep prevention |
  | **Idle Only** | `-i` | soft amber | prevents idle system sleep; display may dim |
  | **Idle + Display** | `-di` | soft coral | prevents idle sleep **and** keeps the display on |
- **Timed sessions** — keep awake for 30 min / 1 h / 2 h, or pick **Custom…**
  (1–1440 minutes). The timer applies to the **currently selected mode** (or the
  last one you armed). While it runs, the remaining time ticks live right next
  to the cup (`12:34`, or `1:23:45`) and in the menu header; the app disarms
  itself at the deadline.
- **Agent online lights** — the menu shows which coding agents are currently
  running, each with its own color dot: 🟠 Claude · 🟢 Codex · 🔵 WorkBuddy ·
  🟣 ZCode · 🟡 OpenCode. Online = lit; offline = the row is hidden entirely.
  Processes are read directly from the kernel (executable path and arguments),
  fresh on every menu open and every 60 s in the background.
- **Global hotkey** — `Ctrl+Alt+C` cycles through the three modes from any app.
- **Auto: watch agents** *(opt-in)* — arms Idle + Display while a watched agent
  is working, and disarms within about a minute after it exits. Command-line
  sessions count. The Claude, Codex/ChatGPT and OpenCode desktop apps only light
  their row, so leaving them open does not keep your Mac awake. WorkBuddy and
  ZCode have no separate session to detect, so their open app counts.
- **Launch at Login** — plain toggle in the menu (LaunchAgent-based).
- **Low-battery guard and notifications** — on battery at 20 % or less, cafe
  turns sleep prevention off. It notifies you about that, when a timed session
  ends, and if `caffeinate` stops unexpectedly.
- **Config file** — `~/Library/Application Support/cafe/config.json`, read at
  launch: `low_battery_percent` (0 disables), `hotkey` (e.g. `ctrl+alt+KeyC`,
  empty disables) and `watch_agents`. The first launch follows the system
  language. Note that closing the lid still puts a Mac to sleep.
- **中英双语** — “语言：中文 / Language: English” 菜单项一键切换中英文 UI
  (菜单、tooltip、倒计时)，选择持久化。Bilingual menu/tooltip/countdown with a
  one-click toggle; the choice persists across launches.
- **State at a glance** — a hollow cup means off and follows the menu bar's
  light or dark look; a filled amber or coral cup means armed.
- **No leaked processes.** The `caffeinate` child is tracked and killed on every
  mode change and on quit/panic (`Drop` guarantee). Spawned children also get
  `-w <cafe pid>`, so even a `kill -9` of cafe cannot orphan sleep prevention.
- **Honest UI.** If someone kills `caffeinate` externally, the icon reverts to
  Off within seconds instead of lying.
- **Menu bar only.** Runs as an accessory — no Dock icon, no main window.
- **Universal binary** — one `.app` for Apple Silicon and Intel Macs.

## Requirements

- macOS 12.0 (Monterey) or newer
- Rust 1.85+ (only needed to build from source)

## Install

### Option A — build the `.app` bundle (recommended)

```sh
git clone https://github.com/Anthemty/cafe.git
cd cafe
./make-app.sh          # produces dist/cafe.app
open dist/cafe.app
```

The bundle you build is ad-hoc signed and runs directly. A copy downloaded from
Releases is not notarized, so macOS blocks it the first time: open **System
Settings → Privacy & Security** and click **Open Anyway**.

### Option B — run the raw binary

```sh
cargo build --release
./target/release/cafe
```

A coffee cup appears in the menu bar. Click it, pick a mode, and your Mac stays
awake until you switch back to **Off** or **Quit**.

> 💡 The raw binary has no app icon; `make-app.sh` is the way to get the full
> experience (app icon, proper name in Force Quit, clean LSUIElement behavior).

## How it works

cafe spawns and supervises a single `caffeinate` child process, restarting it
with different flags when you switch modes:

```
mode change ──► Supervisor::enter(mode) ──► kill old child ──► spawn new child
                                                  │
                          (caffeinate flags from Mode::caffeinate_args)
```

The state machine, agent matching and supervisor are plain Rust with unit tests;
the AppKit layer on top stays thin.

## Project layout

```
src/
  main.rs         entry point, global hotkey
  app.rs          state ↔ supervisor ↔ UI
  controller.rs   AppKit callbacks
  menu.rs         menu construction
  dialog.rs       custom timer dialog
  session.rs      pure state machine (mode, timer, auto, battery)
  supervisor.rs   caffeinate child-process lifecycle
  agents.rs       agent process detection
  state.rs        modes, strings, config
  login.rs        launch-at-login
  system.rs       battery, notifications, system language
  icon.rs         cup icons and agent dots
make-app.sh       Build the .app bundle and generate the app icon
resources/        Generated icon assets (AppIcon.icns)
```

## Develop

```sh
cargo build         # debug build
cargo test          # run supervisor unit tests
cargo clippy        # lint
./make-app.sh       # full release .app
```

## Why not just `caffeinate -i &`?

You can — but you'll forget it's running, leave for the night, and come back to
a hot laptop with a dead battery. cafe makes the state **visible** (the icon
color) and trivial to toggle off.

## Roadmap

Possible future additions (not yet implemented):
- [ ] Homebrew tap
- [ ] Signed/notarized builds

## Contributing

Contributions are welcome! Please open an issue first to discuss what you'd like
to change. Run `cargo fmt`, `cargo clippy`, and `cargo test` before submitting.

## License

This project is licensed under the [MIT License](LICENSE).

Copyright © 2026 [Anthemty](https://github.com/Anthemty).
