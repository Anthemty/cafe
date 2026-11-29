//! Glue between the pure [`Session`], the `caffeinate` supervisor and AppKit.

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{sel, MainThreadMarker};
use objc2_app_kit::{
    NSCellImagePosition, NSControlStateValue, NSControlStateValueMixed, NSControlStateValueOff,
    NSControlStateValueOn, NSFont, NSFontWeightRegular, NSImage, NSStatusItem,
};
use objc2_foundation::{NSDate, NSRunLoop, NSRunLoopCommonModes, NSString, NSTimer};

use crate::agents::{self, Presence, AGENTS};
use crate::controller::CafeController;
use crate::icon;
use crate::login::{self, LoginState};
use crate::menu::MenuItems;
use crate::session::{Effect, Notice, Session};
use crate::state::{
    countdown_text, format_clock, save_preferences, timer_label, Config, Lang, Mode, Text,
    TIMER_PRESETS,
};
use crate::supervisor::Supervisor;
use crate::system;

/// Background agent/battery check. Opening the menu rescans agents anyway.
const POLL_INTERVAL: f64 = 60.0;
/// How often an armed session without a countdown checks on `caffeinate`.
const HEALTH_INTERVAL: f64 = 5.0;

pub struct App {
    session: Session,
    supervisor: Supervisor,
    config: Config,
    lang: Lang,
    presence: Vec<Presence>,
    status_item: Retained<NSStatusItem>,
    items: MenuItems,
    dots: Vec<Retained<NSImage>>,
    /// Icon currently on the button, to avoid re-rendering every refresh.
    shown_icon: Option<(Mode, Lang)>,
    /// Runs only while armed: `(interval, timer)`.
    ticker: Option<(f64, Retained<NSTimer>)>,
    controller: Retained<CafeController>,
    /// Last failure, shown in the menu until the next success.
    error: Option<String>,
    hotkey_error: Option<String>,
}

fn now() -> f64 {
    NSDate::now().timeIntervalSinceReferenceDate()
}

/// A repeating timer in the common run loop modes, so it also fires while the
/// menu is open.
fn repeating_timer(target: &AnyObject, selector: Sel, interval: f64) -> Retained<NSTimer> {
    // SAFETY: `target` implements `selector` taking the timer, and the timer is
    // added to the current (main) run loop.
    unsafe {
        let timer = NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(
            interval, target, selector, None, true,
        );
        timer.setTolerance(interval / 10.0);
        NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
        timer
    }
}

fn check(on: bool) -> NSControlStateValue {
    if on {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    }
}

impl App {
    pub fn new(
        config: Config,
        status_item: Retained<NSStatusItem>,
        items: MenuItems,
        controller: Retained<CafeController>,
    ) -> Self {
        Self {
            session: Session::new(config.last_mode, config.auto_watch),
            supervisor: Supervisor::new(),
            lang: config.lang,
            config,
            presence: vec![Presence::Offline; AGENTS.len()],
            status_item,
            items,
            dots: icon::agent_dots(),
            shown_icon: None,
            ticker: None,
            controller,
            error: None,
            hotkey_error: None,
        }
    }

    /// First scan and the permanent background poll.
    pub fn start(&mut self, mtm: MainThreadMarker) {
        // The run loop retains the timer for the life of the process.
        repeating_timer(&self.controller, sel!(pollFire:), POLL_INTERVAL);
        self.refresh_ui(mtm);
        self.poll(mtm);
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    pub fn report_hotkey_error(&mut self, detail: String, mtm: MainThreadMarker) {
        self.hotkey_error = Some(detail);
        self.refresh_ui(mtm);
    }

    pub fn select_mode(&mut self, mode: Mode, mtm: MainThreadMarker) {
        let effect = self.session.select(mode);
        self.apply(effect, mtm);
        self.persist();
    }

    pub fn cycle_mode(&mut self, mtm: MainThreadMarker) {
        self.select_mode(self.session.mode().next_in_cycle(), mtm);
    }

    pub fn start_timer(&mut self, minutes: u64, mtm: MainThreadMarker) {
        let effect = self.session.start_timer(minutes, now());
        self.apply(effect, mtm);
        self.persist();
    }

    pub fn toggle_auto(&mut self, mtm: MainThreadMarker) {
        let on = !self.session.auto_watch();
        if on {
            self.presence = agents::detect();
            self.session.observe(
                agents::any_active(&self.presence, &self.config.watch_agents),
                system::battery_low(self.config.low_battery_percent),
            );
        }
        let effect = self.session.set_auto_watch(on);
        self.apply(effect, mtm);
        self.persist();
    }

    pub fn toggle_login(&mut self, mtm: MainThreadMarker) {
        let enable = login::state() != LoginState::On;
        self.error = login::set_enabled(enable)
            .err()
            .map(|e| format!("{}: {e}", self.lang.text(Text::LoginFailed)));
        self.refresh_ui(mtm);
    }

    pub fn toggle_lang(&mut self, mtm: MainThreadMarker) {
        self.lang = self.lang.next();
        self.refresh_ui(mtm);
        self.persist();
    }

    pub fn shutdown(&mut self) {
        self.supervisor.stop();
    }

    /// Menu is about to open: make everything accurate.
    pub fn menu_opening(&mut self, mtm: MainThreadMarker) {
        self.check_session(mtm);
        self.scan_agents(mtm);
    }

    /// Background poll: battery guard, then agents.
    pub fn poll(&mut self, mtm: MainThreadMarker) {
        self.check_session(mtm);
        let low = system::battery_low(self.config.low_battery_percent);
        let effect = self.session.battery(low);
        self.apply(effect, mtm);
        self.scan_agents(mtm);
    }

    /// Ticker while armed: countdown, deadline and child health.
    pub fn tick(&mut self, mtm: MainThreadMarker) {
        self.check_session(mtm);
        if self.session.timer().is_some() {
            self.refresh_countdown(mtm);
        }
    }

    fn check_session(&mut self, mtm: MainThreadMarker) {
        let effect = self.session.tick(now());
        if effect != Effect::default() {
            self.apply(effect, mtm);
        } else if self.supervisor.take_exited() {
            let effect = self.session.child_exited(now());
            self.apply(effect, mtm);
        }
    }

    fn scan_agents(&mut self, mtm: MainThreadMarker) {
        self.presence = agents::detect();
        let active = agents::any_active(&self.presence, &self.config.watch_agents);
        let effect = self.session.agents(active);
        self.apply(effect, mtm);
    }

    /// Carry out a transition's side effects and redraw.
    fn apply(&mut self, effect: Effect, mtm: MainThreadMarker) {
        if let Some(spawn) = effect.spawn {
            match self.supervisor.enter(spawn.mode, spawn.timeout_secs) {
                Ok(()) => self.error = None,
                Err(e) => {
                    eprintln!("cafe: failed to spawn caffeinate: {e}");
                    self.error = Some(format!("{}: {e}", self.lang.text(Text::SpawnFailed)));
                    self.session.spawn_failed();
                }
            }
        }
        if let Some(notice) = effect.notice {
            let text = match notice {
                Notice::TimerEnded => Text::NoticeTimerEnded,
                Notice::LowBattery => Text::NoticeLowBattery,
                Notice::ChildDied => Text::NoticeChildDied,
            };
            system::notify(self.lang.text(text));
        }
        self.sync_ticker();
        self.refresh_ui(mtm);
    }

    /// No wakeups while Off; every second only while a countdown is visible.
    fn sync_ticker(&mut self) {
        let wanted = match (self.session.mode(), self.session.timer()) {
            (Mode::Off, _) => None,
            (_, Some(_)) => Some(1.0),
            (_, None) => Some(HEALTH_INTERVAL),
        };
        if self.ticker.as_ref().map(|t| t.0) == wanted {
            return;
        }
        if let Some((_, timer)) = self.ticker.take() {
            timer.invalidate();
        }
        self.ticker = wanted.map(|interval| {
            let timer = repeating_timer(&self.controller, sel!(tickFire:), interval);
            (interval, timer)
        });
    }

    fn persist(&self) {
        if let Err(e) = save_preferences(
            self.session.last_armed(),
            self.session.auto_watch(),
            self.lang,
        ) {
            eprintln!("cafe: could not save config: {e}");
        }
    }

    fn remaining_secs(&self) -> Option<f64> {
        self.session.timer().map(|t| (t.deadline - now()).max(0.0))
    }

    /// The parts that change every second.
    fn refresh_countdown(&self, mtm: MainThreadMarker) {
        let remaining = self.remaining_secs();
        let clock = remaining
            .map(|s| format_clock(s.ceil() as u64))
            .unwrap_or_default();
        let mut tooltip = self.session.mode().tooltip(self.lang).to_string();
        if let Some(secs) = remaining {
            let minutes = (secs / 60.0).ceil() as u64;
            tooltip = format!("{tooltip} — {}", countdown_text(minutes, self.lang));
        }
        if let Some(button) = self.status_item.button(mtm) {
            button.setTitle(&NSString::from_str(&clock));
            button.setToolTip(Some(&NSString::from_str(&tooltip)));
        }
        let header = if clock.is_empty() {
            "☕ cafe".to_string()
        } else {
            format!("☕ cafe — {clock}")
        };
        self.items.header.setTitle(&NSString::from_str(&header));
    }

    /// Sync every UI surface with the current state.
    fn refresh_ui(&mut self, mtm: MainThreadMarker) {
        let lang = self.lang;
        let mode = self.session.mode();

        if let Some(button) = self.status_item.button(mtm) {
            if self.shown_icon != Some((mode, lang)) {
                if let Some(image) = icon::mode_icon(mode, lang) {
                    button.setImage(Some(&image));
                    button.setImagePosition(NSCellImagePosition::ImageLeading);
                    // Equal-width digits keep the countdown from jittering.
                    // SAFETY: reading an AppKit font-weight constant.
                    let weight = unsafe { NSFontWeightRegular };
                    let size = NSFont::menuBarFontOfSize(0.0).pointSize();
                    button.setFont(Some(&NSFont::monospacedDigitSystemFontOfSize_weight(
                        size, weight,
                    )));
                    self.shown_icon = Some((mode, lang));
                }
            }
        }
        self.refresh_countdown(mtm);

        let items = &self.items;
        let title = |item: &objc2_app_kit::NSMenuItem, text: &str| {
            item.setTitle(&NSString::from_str(text));
        };

        match self.error.as_ref().or(self.hotkey_error.as_ref()) {
            Some(message) => {
                title(&items.error, &format!("⚠ {message}"));
                items.error.setHidden(false);
            }
            None => items.error.setHidden(true),
        }
        for (m, item) in Mode::ALL.iter().zip(&items.modes) {
            title(item, m.label(lang));
            item.setState(check(*m == mode));
        }
        for (((agent, presence), item), dot) in AGENTS
            .iter()
            .zip(&self.presence)
            .zip(&items.agents)
            .zip(&self.dots)
        {
            // Explain why an online light is not keeping auto mode armed.
            let only_app = *presence == Presence::App
                && !agents::arms(agent, *presence, &self.config.watch_agents);
            if only_app && self.session.auto_watch() {
                title(
                    item,
                    &format!("{} {}", agent.label, lang.text(Text::AppOnly)),
                );
            } else {
                title(item, agent.label);
            }
            item.setImage(Some(dot));
            item.setHidden(*presence == Presence::Offline);
        }
        let running = self.session.timer().map(|t| t.minutes);
        for (&minutes, item) in TIMER_PRESETS.iter().zip(&items.timers) {
            title(item, &timer_label(minutes, lang));
            item.setState(check(running == Some(minutes)));
        }
        title(&items.custom, lang.text(Text::Custom));
        items
            .custom
            .setState(check(running.is_some_and(|m| !TIMER_PRESETS.contains(&m))));
        title(&items.login, lang.text(Text::LaunchAtLogin));
        items.login.setState(match login::state() {
            LoginState::On => NSControlStateValueOn,
            LoginState::OtherCopy => NSControlStateValueMixed,
            LoginState::Off => NSControlStateValueOff,
        });
        title(&items.auto, lang.text(Text::AutoWatch));
        items.auto.setState(check(self.session.auto_watch()));
        title(&items.lang, lang.toggle_label());
        title(&items.quit, lang.text(Text::Quit));
    }
}
