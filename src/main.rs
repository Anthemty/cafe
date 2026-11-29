//! cafe — a macOS menu bar keep-awake tool built on `caffeinate`.
//!
//! `session` holds the pure state machine, `app` connects it to the supervisor
//! and the UI, `controller` receives AppKit callbacks. The activation policy is
//! `.accessory`, so the raw binary also runs without a Dock icon.

use std::cell::RefCell;
use std::rc::Rc;

use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use objc2::rc::{autoreleasepool, Retained};
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSStatusBar, NSVariableStatusItemLength,
};

mod agents;
mod app;
mod controller;
mod dialog;
mod icon;
mod login;
mod menu;
mod session;
mod state;
mod supervisor;
mod system;

use controller::CafeController;

thread_local! {
    /// Lets the hotkey callback, which must be `Send + Sync`, reach the
    /// main-thread-only controller.
    static CONTROLLER: RefCell<Option<Retained<CafeController>>> = const { RefCell::new(None) };
}

/// Register the global hotkey. The returned manager must stay alive.
fn register_hotkey(spec: &str) -> Result<Option<GlobalHotKeyManager>, String> {
    if spec.trim().is_empty() {
        return Ok(None);
    }
    let hotkey: HotKey = spec.parse().map_err(|e| format!("{spec}: {e}"))?;
    let manager = GlobalHotKeyManager::new().map_err(|e| e.to_string())?;
    manager
        .register(hotkey)
        .map_err(|e| format!("{spec}: {e}"))?;
    // Carbon delivers hotkey events on the main event loop, so act directly.
    GlobalHotKeyEvent::set_event_handler(Some(|event: GlobalHotKeyEvent| {
        if event.state() != HotKeyState::Pressed {
            return;
        }
        let controller = CONTROLLER.with(|c| c.borrow().clone());
        if let Some(controller) = controller {
            controller.with_app(|app, mtm| app.cycle_mode(mtm));
        }
    }));
    Ok(Some(manager))
}

fn main() {
    // A menu bar app has no visible stderr when launched via `open`.
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("cafe panicked: {info}");
        eprintln!("{msg}");
        state::append_panic_log(&msg);
    }));

    let mtm = MainThreadMarker::new().expect("cafe must run on the main thread");

    let ns_app = NSApplication::sharedApplication(mtm);
    ns_app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    ns_app.setMainMenu(Some(&menu::edit_main_menu(mtm)));

    let config = state::load_config(system::system_lang());
    let hotkey_spec = config.hotkey.clone();

    let status_item =
        NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    let controller = CafeController::new(mtm);
    let (status_menu, items) = menu::build(&controller, mtm);
    status_item.setMenu(Some(&status_menu));

    let app = Rc::new(RefCell::new(app::App::new(
        config,
        status_item,
        items,
        controller.clone(),
    )));
    controller.attach(app.clone());
    CONTROLLER.with(|c| *c.borrow_mut() = Some(controller.clone()));

    app.borrow_mut().start(mtm);

    let _hotkey_manager = match register_hotkey(&hotkey_spec) {
        Ok(manager) => manager,
        Err(e) => {
            eprintln!("cafe: hotkey: {e}");
            let mut app = app.borrow_mut();
            let message = format!("{}: {e}", app.lang().text(state::Text::HotkeyFailed));
            app.report_hotkey_error(message, mtm);
            None
        }
    };

    // Blocks until the app terminates.
    autoreleasepool(|_| ns_app.run());
}
