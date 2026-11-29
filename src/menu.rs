//! Menu construction. Titles that depend on language or state are filled in by
//! `App::refresh_ui`.

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{NSMenu, NSMenuItem};
use objc2_foundation::NSString;

use crate::agents::AGENTS;
use crate::controller::CafeController;
use crate::state::{Mode, TIMER_PRESETS};

/// What a clicked menu item means; round-trips through the item's tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Mode(Mode),
    Timer(u64),
    CustomTimer,
    ToggleLogin,
    ToggleAuto,
    ToggleLang,
}

impl Action {
    fn all() -> impl Iterator<Item = Action> {
        Mode::ALL
            .into_iter()
            .map(Action::Mode)
            .chain(TIMER_PRESETS.iter().map(|&m| Action::Timer(m)))
            .chain([
                Action::CustomTimer,
                Action::ToggleLogin,
                Action::ToggleAuto,
                Action::ToggleLang,
            ])
    }

    fn tag(self) -> isize {
        // Tag 0 is AppKit's default, so start at 1.
        Self::all().position(|a| a == self).map_or(0, |i| i + 1) as isize
    }

    pub fn from_tag(tag: isize) -> Option<Action> {
        let index = usize::try_from(tag).ok()?.checked_sub(1)?;
        Self::all().nth(index)
    }
}

/// Handles to every item the app mutates after construction.
pub struct MenuItems {
    pub header: Retained<NSMenuItem>,
    pub error: Retained<NSMenuItem>,
    /// Same order as `Mode::ALL`.
    pub modes: Vec<Retained<NSMenuItem>>,
    /// Same order as `AGENTS`.
    pub agents: Vec<Retained<NSMenuItem>>,
    /// Same order as `TIMER_PRESETS`.
    pub timers: Vec<Retained<NSMenuItem>>,
    pub custom: Retained<NSMenuItem>,
    pub login: Retained<NSMenuItem>,
    pub auto: Retained<NSMenuItem>,
    pub lang: Retained<NSMenuItem>,
    pub quit: Retained<NSMenuItem>,
}

pub fn build(controller: &CafeController, mtm: MainThreadMarker) -> (Retained<NSMenu>, MenuItems) {
    let menu = NSMenu::new(mtm);
    menu.setAutoenablesItems(false);

    let add = |item: Retained<NSMenuItem>| {
        menu.addItem(&item);
        item
    };
    let separator = || menu.addItem(&NSMenuItem::separatorItem(mtm));
    let label = || {
        let item = NSMenuItem::new(mtm);
        item.setEnabled(false);
        item
    };
    let bound = |selector: Sel| {
        let item = NSMenuItem::new(mtm);
        let target: &AnyObject = controller;
        // SAFETY: the controller lives for the whole process and implements
        // `selector`; target/action are non-owning references in AppKit.
        unsafe {
            item.setTarget(Some(target));
            item.setAction(Some(selector));
        }
        item
    };
    let action = |a: Action| {
        let item = bound(sel!(selectAction:));
        item.setTag(a.tag());
        item
    };

    let header = add(label());
    let error = add(label());
    error.setHidden(true);
    separator();
    let modes = Mode::ALL.map(|m| add(action(Action::Mode(m)))).to_vec();
    // Hidden until online, inside the mode group so no stray separators show.
    let agents = AGENTS
        .iter()
        .map(|_| {
            let item = add(label());
            item.setHidden(true);
            item
        })
        .collect();
    separator();
    let timers = TIMER_PRESETS
        .iter()
        .map(|&m| add(action(Action::Timer(m))))
        .collect();
    let custom = add(action(Action::CustomTimer));
    separator();
    let login = add(action(Action::ToggleLogin));
    let auto = add(action(Action::ToggleAuto));
    let lang = add(action(Action::ToggleLang));
    separator();
    let quit = add(bound(sel!(quitAction:)));

    menu.setDelegate(Some(ProtocolObject::from_ref(controller)));

    (
        menu,
        MenuItems {
            header,
            error,
            modes,
            agents,
            timers,
            custom,
            login,
            auto,
            lang,
            quit,
        },
    )
}

/// An accessory app shows no menu bar, but ⌘X/⌘C/⌘V/⌘A in the custom-timer
/// field are only dispatched through a main menu's key equivalents.
pub fn edit_main_menu(mtm: MainThreadMarker) -> Retained<NSMenu> {
    let edit = NSMenu::new(mtm);
    for (title, selector, key) in [
        ("Cut", sel!(cut:), "x"),
        ("Copy", sel!(copy:), "c"),
        ("Paste", sel!(paste:), "v"),
        ("Select All", sel!(selectAll:), "a"),
    ] {
        // SAFETY: standard responder-chain selectors with no explicit target.
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(title),
                Some(selector),
                &NSString::from_str(key),
            )
        };
        edit.addItem(&item);
    }
    let holder = NSMenuItem::new(mtm);
    holder.setSubmenu(Some(&edit));
    let main = NSMenu::new(mtm);
    main.addItem(&holder);
    main
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_roundtrip_and_are_unique() {
        for a in Action::all() {
            assert_ne!(a.tag(), 0);
            assert_eq!(Action::from_tag(a.tag()), Some(a));
        }
        assert_eq!(Action::from_tag(0), None);
        assert_eq!(Action::from_tag(-1), None);
        assert_eq!(Action::from_tag(999), None);
    }
}
