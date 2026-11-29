//! Pure keep-awake state machine: every transition of mode, timer, auto-watch
//! and battery guard happens here, with no AppKit or process dependencies.

use crate::state::Mode;

/// A child exiting this close to the deadline counts as the timer ending
/// (`caffeinate -t` and our own tick race each other).
const DEADLINE_SLACK_SECS: f64 = 2.0;

/// Something the user should be told about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    TimerEnded,
    LowBattery,
    ChildDied,
}

/// A request to (re)start or stop `caffeinate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spawn {
    pub mode: Mode,
    pub timeout_secs: Option<u64>,
}

/// What the caller must do after a transition.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Effect {
    pub spawn: Option<Spawn>,
    pub notice: Option<Notice>,
}

/// A running timed session. `deadline` is in the caller's clock, in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timer {
    pub minutes: u64,
    pub deadline: f64,
}

#[derive(Debug)]
pub struct Session {
    mode: Mode,
    timer: Option<Timer>,
    auto_watch: bool,
    last_armed: Mode,
    agents_active: bool,
    battery_low: bool,
}

impl Session {
    /// Always starts disarmed; auto-watch arms on the first agent report.
    pub fn new(last_armed: Mode, auto_watch: bool) -> Self {
        Self {
            mode: Mode::Off,
            timer: None,
            auto_watch,
            last_armed,
            agents_active: false,
            battery_low: false,
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn timer(&self) -> Option<Timer> {
        self.timer
    }

    pub fn auto_watch(&self) -> bool {
        self.auto_watch
    }

    /// The last mode the user armed by hand (never auto mode's choice).
    pub fn last_armed(&self) -> Mode {
        self.last_armed
    }

    /// Manual mode selection: cancels auto-watch and any timer.
    pub fn select(&mut self, mode: Mode) -> Effect {
        self.auto_watch = false;
        self.timer = None;
        self.mode = mode;
        self.remember(mode);
        spawn(mode, None)
    }

    /// Timed session on the current mode, or the last armed one when Off.
    pub fn start_timer(&mut self, minutes: u64, now: f64) -> Effect {
        let target = match (self.mode, self.last_armed) {
            (Mode::Off, Mode::Off) => Mode::IdleOnly,
            (Mode::Off, last) => last,
            (current, _) => current,
        };
        let secs = minutes * 60;
        self.auto_watch = false;
        self.mode = target;
        self.remember(target);
        self.timer = Some(Timer {
            minutes,
            deadline: now + secs as f64,
        });
        spawn(target, Some(secs))
    }

    /// Turning auto-watch on drops any timer and decides immediately; turning
    /// it off leaves the current mode alone.
    pub fn set_auto_watch(&mut self, on: bool) -> Effect {
        self.auto_watch = on;
        if !on {
            return Effect::default();
        }
        self.timer = None;
        self.mode = self.auto_target();
        spawn(self.mode, None)
    }

    /// Record current facts without acting on them, ahead of enabling
    /// auto-watch.
    pub fn observe(&mut self, agents_active: bool, battery_low: bool) {
        self.agents_active = agents_active;
        self.battery_low = battery_low;
    }

    /// Report whether any watched agent is active.
    pub fn agents(&mut self, active: bool) -> Effect {
        self.agents_active = active;
        self.reconcile()
    }

    /// Report the battery guard. Disarms once when the battery becomes low;
    /// the user may still re-arm by hand afterwards.
    pub fn battery(&mut self, low: bool) -> Effect {
        let became_low = low && !self.battery_low;
        self.battery_low = low;
        if became_low && self.mode != Mode::Off {
            self.disarm();
            return Effect {
                spawn: spawn(Mode::Off, None).spawn,
                notice: Some(Notice::LowBattery),
            };
        }
        self.reconcile()
    }

    /// Clock tick: ends an expired timer.
    pub fn tick(&mut self, now: f64) -> Effect {
        match self.timer {
            Some(t) if now >= t.deadline => {
                self.disarm();
                Effect {
                    spawn: spawn(Mode::Off, None).spawn,
                    notice: Some(Notice::TimerEnded),
                }
            }
            _ => Effect::default(),
        }
    }

    /// `caffeinate` exited without being asked to.
    pub fn child_exited(&mut self, now: f64) -> Effect {
        if self.mode == Mode::Off {
            return Effect::default();
        }
        let expired = self
            .timer
            .is_some_and(|t| t.deadline - now <= DEADLINE_SLACK_SECS);
        self.disarm();
        Effect {
            spawn: None,
            notice: Some(if expired {
                Notice::TimerEnded
            } else {
                Notice::ChildDied
            }),
        }
    }

    /// `caffeinate` could not be started.
    pub fn spawn_failed(&mut self) {
        self.disarm();
    }

    fn remember(&mut self, mode: Mode) {
        if mode != Mode::Off {
            self.last_armed = mode;
        }
    }

    fn disarm(&mut self) {
        self.mode = Mode::Off;
        self.timer = None;
    }

    fn auto_target(&self) -> Mode {
        if self.agents_active && !self.battery_low {
            Mode::IdleAndDisplay
        } else {
            Mode::Off
        }
    }

    fn reconcile(&mut self) -> Effect {
        if !self.auto_watch || self.mode == self.auto_target() {
            return Effect::default();
        }
        self.mode = self.auto_target();
        spawn(self.mode, None)
    }
}

fn spawn(mode: Mode, timeout_secs: Option<u64>) -> Effect {
    Effect {
        spawn: Some(Spawn { mode, timeout_secs }),
        notice: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Session {
        Session::new(Mode::Off, false)
    }

    #[test]
    fn starts_off_even_when_a_mode_was_remembered() {
        assert_eq!(Session::new(Mode::IdleAndDisplay, false).mode(), Mode::Off);
    }

    #[test]
    fn timer_from_off_uses_last_armed_or_idle_only() {
        let mut s = fresh();
        s.start_timer(30, 0.0);
        assert_eq!(s.mode(), Mode::IdleOnly);

        let mut s = Session::new(Mode::IdleAndDisplay, false);
        let e = s.start_timer(30, 100.0);
        assert_eq!(s.mode(), Mode::IdleAndDisplay);
        assert_eq!(e.spawn.unwrap().timeout_secs, Some(1800));
        assert_eq!(
            s.timer(),
            Some(Timer {
                minutes: 30,
                deadline: 1900.0
            })
        );
    }

    #[test]
    fn timer_keeps_current_mode() {
        let mut s = Session::new(Mode::IdleAndDisplay, false);
        s.select(Mode::IdleOnly);
        s.start_timer(60, 0.0);
        assert_eq!(s.mode(), Mode::IdleOnly);
    }

    #[test]
    fn timer_ends_at_deadline_only() {
        let mut s = fresh();
        s.start_timer(1, 0.0);
        assert_eq!(s.tick(59.0), Effect::default());
        assert_eq!(s.tick(60.0).notice, Some(Notice::TimerEnded));
        assert_eq!(s.mode(), Mode::Off);
        assert_eq!(s.timer(), None);
    }

    #[test]
    fn manual_selection_cancels_timer_and_auto() {
        let mut s = fresh();
        s.set_auto_watch(true);
        s.start_timer(30, 0.0);
        assert!(!s.auto_watch());
        s.select(Mode::IdleOnly);
        assert_eq!(s.timer(), None);
    }

    #[test]
    fn enabling_auto_drops_a_running_timer() {
        let mut s = fresh();
        s.start_timer(30, 0.0);
        s.agents(true);
        let e = s.set_auto_watch(true);
        assert_eq!(s.timer(), None);
        assert_eq!(e.spawn.unwrap().timeout_secs, None);
        assert_eq!(s.tick(10_000.0), Effect::default());
        assert_eq!(s.mode(), Mode::IdleAndDisplay);
    }

    #[test]
    fn auto_follows_agents_without_touching_last_armed() {
        let mut s = Session::new(Mode::IdleOnly, true);
        assert_eq!(s.agents(true).spawn.unwrap().mode, Mode::IdleAndDisplay);
        assert_eq!(s.agents(true), Effect::default());
        assert_eq!(s.agents(false).spawn.unwrap().mode, Mode::Off);
        assert_eq!(s.last_armed(), Mode::IdleOnly);
    }

    #[test]
    fn auto_rearms_after_the_child_dies() {
        let mut s = Session::new(Mode::Off, true);
        s.agents(true);
        assert_eq!(s.child_exited(0.0).notice, Some(Notice::ChildDied));
        assert_eq!(s.mode(), Mode::Off);
        assert_eq!(s.agents(true).spawn.unwrap().mode, Mode::IdleAndDisplay);
    }

    #[test]
    fn child_death_during_timer_is_reported() {
        let mut s = fresh();
        s.start_timer(30, 0.0);
        assert_eq!(s.child_exited(10.0).notice, Some(Notice::ChildDied));
        assert_eq!(s.timer(), None);

        s.start_timer(1, 0.0);
        assert_eq!(s.child_exited(59.5).notice, Some(Notice::TimerEnded));
    }

    #[test]
    fn low_battery_disarms_once_and_blocks_auto() {
        let mut s = Session::new(Mode::Off, true);
        s.agents(true);
        assert_eq!(s.battery(true).notice, Some(Notice::LowBattery));
        assert_eq!(s.agents(true), Effect::default());
        assert_eq!(s.mode(), Mode::Off);
        assert_eq!(s.battery(false).spawn.unwrap().mode, Mode::IdleAndDisplay);
    }

    #[test]
    fn manual_rearm_survives_a_still_low_battery() {
        let mut s = fresh();
        s.select(Mode::IdleOnly);
        s.battery(true);
        s.select(Mode::IdleOnly);
        assert_eq!(s.battery(true), Effect::default());
        assert_eq!(s.mode(), Mode::IdleOnly);
    }
}
