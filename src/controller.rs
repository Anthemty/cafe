//! The ObjC controller: menu target/action receiver, `NSMenuDelegate` and
//! `NSTimer` target in one.

use std::cell::RefCell;
use std::rc::Rc;

use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSApplication, NSMenu, NSMenuDelegate, NSMenuItem};

use crate::app::App;
use crate::dialog::prompt_custom_minutes;
use crate::menu::Action;

#[derive(Default)]
pub struct Ivars {
    app: RefCell<Option<Rc<RefCell<App>>>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "CafeController"]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    pub struct CafeController;

    unsafe impl NSObjectProtocol for CafeController {}

    unsafe impl NSMenuDelegate for CafeController {
        #[unsafe(method(menuNeedsUpdate:))]
        fn menu_needs_update(&self, _menu: &NSMenu) {
            self.with_app(|app, mtm| app.menu_opening(mtm));
        }
    }

    impl CafeController {
        #[unsafe(method(selectAction:))]
        fn select_action(&self, sender: &NSMenuItem) {
            let Some(action) = Action::from_tag(sender.tag()) else {
                return;
            };
            if action == Action::CustomTimer {
                // The modal dialog must run without a state borrow.
                let mut lang = None;
                self.with_app(|app, _| lang = Some(app.lang()));
                let mtm = self.mtm();
                if let Some(minutes) = lang.and_then(|l| prompt_custom_minutes(l, mtm)) {
                    self.with_app(|app, mtm| app.start_timer(minutes, mtm));
                }
                return;
            }
            self.with_app(|app, mtm| match action {
                Action::Mode(mode) => app.select_mode(mode, mtm),
                Action::Timer(minutes) => app.start_timer(minutes, mtm),
                Action::ToggleLogin => app.toggle_login(mtm),
                Action::ToggleAuto => app.toggle_auto(mtm),
                Action::ToggleLang => app.toggle_lang(mtm),
                Action::CustomTimer => {}
            });
        }

        /// Disarm first so no child is left behind.
        #[unsafe(method(quitAction:))]
        fn quit_action(&self, _sender: &NSMenuItem) {
            self.with_app(|app, _| app.shutdown());
            NSApplication::sharedApplication(self.mtm()).terminate(None);
        }

        #[unsafe(method(tickFire:))]
        fn tick_fire(&self, _timer: &NSObject) {
            self.with_app(|app, mtm| app.tick(mtm));
        }

        #[unsafe(method(pollFire:))]
        fn poll_fire(&self, _timer: &NSObject) {
            self.with_app(|app, mtm| app.poll(mtm));
        }
    }
);

impl CafeController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        // SAFETY: `NSObject`'s `init` is inherited and the ivars are set.
        unsafe { msg_send![super(this), init] }
    }

    pub fn attach(&self, app: Rc<RefCell<App>>) {
        *self.ivars().app.borrow_mut() = Some(app);
    }

    /// Run `f` on the app state. A re-entrant callback is dropped rather than
    /// allowed to panic inside an ObjC frame.
    pub fn with_app(&self, f: impl FnOnce(&mut App, MainThreadMarker)) {
        let app = self.ivars().app.borrow().clone();
        if let Some(app) = app {
            if let Ok(mut app) = app.try_borrow_mut() {
                f(&mut app, self.mtm());
            }
        }
    }
}
