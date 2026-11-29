# cafe

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [Français](README.fr.md) | Deutsch | [Italiano](README.it.md) | [Português (BR)](README.pt-BR.md) | [Русский](README.ru.md)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org)
[![macOS](https://img.shields.io/badge/platform-macOS%2012%2B-blue.svg)](https://www.apple.com/macos)
[![Made with objc2](https://img.shields.io/badge/built%20with-objc2-9cf)](https://docs.rs/objc2)

> Dein Mac bleibt wach — deshalb heißt es **cafe**. ☕

Ein winziges Menüleisten-Werkzeug für macOS, das das Einschlafen während
Agent-Coding-Sessions verhindert.

Müde davon, dass dein Mac einschläft, während ein Coding-Agent lange
arbeitet? **cafe** stellt eine Kaffeetasse in deine Menüleiste. Klick, Modus
wählen, und dein Mac bleibt wach, bis du ihn wieder ausschaltest. Die Farbe
des Icons zeigt den Zustand auf einen Blick — kein Rätseln mehr, ob
`caffeinate` noch läuft.

In reinem Rust auf dem systemeigenen `caffeinate` gebaut, **ohne WebView** und
**ohne Abhängigkeiten** außer macOS selbst — nur ein ~1-MB-Binary, das in
deiner Menüleiste wohnt.

---

## Funktionen

- **Drei Modi** (exklusiv, im Menü):
  | Modus | `caffeinate`-Flags | Icon-Farbe | Wirkung |
  |-------|--------------------|------------|---------|
  | **Aus** | — | grauer Umriss | kein Ruhemodus-Schutz |
  | **Nur Leerlauf** | `-i` | sanftes Bernstein | verhindert Leerlauf-Ruhezustand; Display darf dimmen |
  | **Leerlauf + Display** | `-di` | sanftes Koralle | verhindert Ruhezustand **und** hält das Display wach |
- **Zeitgesteuerte Sitzungen** — 30 Min. / 1 Std. / 2 Std. wachhalten, oder
  **Benutzerdefiniert…** (1–1440 Minuten). Der Timer gilt für den **aktuell
  gewählten Modus** (oder den zuletzt scharf geschalteten). Während er läuft,
  tickt die Restzeit direkt neben der Tasse (`12:34` oder `1:23:45`) und in
  der Menü-Kopfzeile; die App deaktiviert sich zum Ablauf selbst.
- **Agent-Online-Anzeige** — das Menü zeigt, welche Coding-Agents gerade
  laufen, jeder mit eigenem Farbpunkt: 🟠 Claude · 🟢 Codex · 🔵 WorkBuddy ·
  🟣 ZCode · 🟡 OpenCode. Online = leuchtet; offline = Zeile ausgeblendet.
  Prozesse werden direkt aus dem Kernel gelesen (Programmpfad und Argumente),
  bei jedem Menü-Öffnen und im Hintergrund alle 60 Sekunden.
- **Globales Tastenkürzel** — `Ctrl+Alt+C` rotiert durch die drei Modi aus
  jeder App heraus.
- **Auto: Agenten beobachten** *(Opt-in)* — schaltet Leerlauf + Display ein,
  während ein beobachteter Agent arbeitet, und etwa eine Minute nach dessen Ende
  wieder aus. Kommandozeilen-Sitzungen zählen. Die Desktop-Apps von Claude,
  Codex/ChatGPT und OpenCode lassen nur ihre Zeile leuchten und halten den Mac
  nicht wach. Bei WorkBuddy und ZCode ohne eigene Sitzung zählt die offene App.
- **Bei Anmeldung öffnen** — simpler Schalter im Menü (LaunchAgent-basiert).
- **Akkuschutz und Mitteilungen** — im Akkubetrieb bei höchstens 20 % schaltet
  cafe den Schutz ab. Darüber, über das Ende einer Zeitsitzung und über ein
  unerwartetes Ende von `caffeinate` wirst du benachrichtigt.
- **Konfigurationsdatei** — `~/Library/Application Support/cafe/config.json`, beim
  Start gelesen: `low_battery_percent` (0 deaktiviert), `hotkey` (z. B.
  `ctrl+alt+KeyC`, leer deaktiviert) und `watch_agents`. Der erste Start folgt der
  Systemsprache. Zugeklappt schläft der Mac trotzdem.
- **Zweisprachig Chinesisch/Englisch** — der Menüpunkt „语言:中文 / Language:
  English“ schaltet die UI mit einem Klick zwischen Chinesisch und Englisch
  um (Menü, Tooltip, Countdown); die Wahl wird gespeichert. Die App-UI
  unterstützt derzeit Chinesisch/Englisch.
- **Status auf einen Blick** — eine hohle Tasse heißt aus und folgt dem hellen
  oder dunklen Erscheinungsbild; eine gefüllte bernstein- oder korallenfarbene
  Tasse heißt aktiv.
- **Keine verwaisten Prozesse.** Das `caffeinate`-Kind wird bei jedem
  Moduswechsel und beim Beenden/Panic verfolgt und getötet (`Drop`-Garantie).
  Kinder bekommen zusätzlich `-w <cafe pid>` — selbst ein `kill -9` von cafe
  hinterlässt keinen verwaisten Wachhalter.
- **Ehrliches UI.** Wird `caffeinate` extern beendet, springt das Icon binnen
  Sekunden auf Aus zurück.
- **Nur Menüleiste.** Läuft als Accessory — kein Dock-Icon, kein Hauptfenster.
- **Universal-Binary** — ein `.app` für Apple Silicon und Intel Mac.

## Voraussetzungen

- macOS 12.0 (Monterey) oder neuer
- Rust 1.85+ (nur für den Build aus dem Quellcode)

## Installation

### Option A — das `.app`-Bundle bauen (empfohlen)

```sh
git clone https://github.com/Anthemty/cafe.git
cd cafe
./make-app.sh          # erzeugt dist/cafe.app
open dist/cafe.app
```

Die selbst gebaute App ist ad hoc signiert und startet direkt. Eine aus den
Releases geladene ist nicht notarisiert und wird beim ersten Mal blockiert:
**Systemeinstellungen → Datenschutz & Sicherheit** öffnen und **Dennoch öffnen**
wählen.

### Option B — das rohe Binary direkt ausführen

```sh
cargo build --release
./target/release/cafe
```

Eine Kaffeetasse erscheint in der Menüleiste. Klick, Modus wählen — dein Mac
bleibt wach, bis du auf **Aus** zurück schaltest oder beendest.

> 💡 Das rohe Binary hat kein App-Icon; für das volle Erlebnis (Icon, richtiger
> Name in „Sofort beenden“, sauberes LSUIElement-Verhalten) nutze
> `make-app.sh`.

## Funktionsweise

cafe startet und überwacht genau einen `caffeinate`-Kindprozess und startet
ihn bei jedem Moduswechsel mit anderen Flags neu:

```
Moduswechsel ──► Supervisor::enter(mode) ──► altes Kind töten ──► neues Kind starten
                                                  │
               (caffeinate-Flags aus Mode::caffeinate_args)
```

Zustandsautomat, Agent-Erkennung und Supervisor sind reines Rust mit Unit-Tests;
die AppKit-Schicht bleibt dünn.

## Projektstruktur

```
src/
  main.rs         Einstiegspunkt, Tastenkürzel
  app.rs          Zustand ↔ Supervisor ↔ UI
  controller.rs   AppKit-Callbacks
  menu.rs         Menüaufbau
  dialog.rs       Timer-Dialog
  session.rs      reiner Zustandsautomat
  supervisor.rs   Lebenszyklus von caffeinate
  agents.rs       Agent-Erkennung
  state.rs        Modi, Texte, Konfiguration
  login.rs        Start bei Anmeldung
  system.rs       Akku, Mitteilungen, Sprache
  icon.rs         Tassen-Icons und Punkte
make-app.sh       Baut das .app-Bundle und erzeugt das App-Icon
resources/        Generierte Icon-Assets (AppIcon.icns)
```

## Entwicklung

```sh
cargo build         # Debug-Build
cargo test          # Unit-Tests
cargo clippy        # Lint
./make-app.sh       # Release-.app
```

## Warum nicht einfach `caffeinate -i &`?

Geht — aber du vergisst, dass es läuft, gehst nachts weg und kommst zu einem
heißen Laptop mit leerem Akku zurück. cafe macht den Zustand **sichtbar** (die
Icon-Farbe) und das Ausschalten trivial.

## Roadmap

Mögliche künftige Ergänzungen (noch nicht umgesetzt):
- [ ] Homebrew tap
- [ ] Signierte/notarisierte Builds

## Mitwirken

Beiträge sind willkommen! Bitte öffne zuerst ein Issue, um Änderungen zu
besprechen. Führe vor dem Einreichen `cargo fmt`, `cargo clippy` und
`cargo test` aus.

## Lizenz

Dieses Projekt steht unter der [MIT-Lizenz](LICENSE).

Copyright © 2026 [Anthemty](https://github.com/Anthemty).
