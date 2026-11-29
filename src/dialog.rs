//! The "Custom…" timer dialog.

use objc2::MainThreadMarker;
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSApplication, NSTextField};
use objc2_foundation::{NSSize, NSString};

use crate::state::{parse_custom_minutes, Lang, Text};

/// Ask for a duration in minutes, re-prompting on invalid input. `None` means
/// the user cancelled.
///
/// Must be called WITHOUT holding a borrow of the shared app state: `runModal`
/// spins a run loop in which our timers fire and borrow it.
pub fn prompt_custom_minutes(lang: Lang, mtm: MainThreadMarker) -> Option<u64> {
    // An accessory app is not active when its status menu closes; without this
    // the alert can open behind other windows and miss keyboard input.
    #[allow(deprecated)] // `activate` needs macOS 14; we support 12
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);

    let mut info = Text::CustomInfo;
    let mut entered = String::new();
    loop {
        let alert = NSAlert::new(mtm);
        alert.setMessageText(&NSString::from_str(lang.text(Text::CustomTitle)));
        alert.setInformativeText(&NSString::from_str(lang.text(info)));

        let field = NSTextField::textFieldWithString(&NSString::from_str(&entered), mtm);
        // NSAlert does not size accessory views; the default frame is a sliver.
        field.setFrameSize(NSSize::new(280.0, 24.0));
        field.setPlaceholderString(Some(&NSString::from_str(
            lang.text(Text::CustomPlaceholder),
        )));
        alert.setAccessoryView(Some(&field));
        alert.addButtonWithTitle(&NSString::from_str(lang.text(Text::Start)));
        alert.addButtonWithTitle(&NSString::from_str(lang.text(Text::Cancel)));
        alert.layout();
        alert.window().setInitialFirstResponder(Some(&field));

        if alert.runModal() != NSAlertFirstButtonReturn {
            return None;
        }
        entered = field.stringValue().to_string();
        match parse_custom_minutes(&entered) {
            Some(minutes) => return Some(minutes),
            None => info = Text::CustomInvalid,
        }
    }
}
