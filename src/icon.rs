//! Status bar icons based on the SF Symbol coffee cup.
//!
//! Off is a hollow template cup that follows the menu bar's light/dark
//! appearance; armed modes are filled and tinted, so on/off differs by shape as
//! well as color. Tinting uses `configurationWithHierarchicalColor:` (macOS
//! 12+): `contentTintColor` proved unreliable and `NSImage.withTintColor:` no
//! longer exists on macOS 26.

use objc2::rc::Retained;
use objc2::AnyThread;
use objc2_app_kit::{NSBezierPath, NSColor, NSImage, NSImageSymbolConfiguration};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use crate::agents::AGENTS;
use crate::state::{Lang, Mode};

/// Tint for an armed mode; `None` means "draw as a template image".
fn color_for_mode(mode: Mode) -> Option<(f64, f64, f64)> {
    match mode {
        Mode::Off => None,
        // Soft amber and coral, matched in lightness and saturation so they sit
        // calmly on a dark menu bar.
        Mode::IdleOnly => Some((0.81, 0.68, 0.43)),
        Mode::IdleAndDisplay => Some((0.81, 0.53, 0.43)),
    }
}

/// The menu bar image for `mode`; its accessibility description names the state.
pub fn mode_icon(mode: Mode, lang: Lang) -> Option<Retained<NSImage>> {
    let symbol = match mode {
        Mode::Off => "cup.and.saucer",
        _ => "cup.and.saucer.fill",
    };
    let base = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str(symbol),
        Some(&NSString::from_str(&format!(
            "cafe: {}",
            mode.tooltip(lang)
        ))),
    )?;
    let Some((r, g, b)) = color_for_mode(mode) else {
        base.setTemplate(true);
        return Some(base);
    };
    let color = NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, 1.0);
    let config = NSImageSymbolConfiguration::configurationWithHierarchicalColor(&color);
    Some(base.imageWithSymbolConfiguration(&config).unwrap_or(base))
}

/// A filled dot per agent, the "online" glyph of its menu row.
pub fn agent_dots() -> Vec<Retained<NSImage>> {
    AGENTS.iter().map(|a| dot(a.color)).collect()
}

#[allow(deprecated)] // lockFocus is fine for a fixed-size menu glyph
fn dot((r, g, b): (f64, f64, f64)) -> Retained<NSImage> {
    let image = NSImage::initWithSize(NSImage::alloc(), NSSize::new(16.0, 16.0));
    image.lockFocusFlipped(true);
    NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, 1.0).set();
    let rect = NSRect::new(NSPoint::new(3.0, 3.0), NSSize::new(10.0, 10.0));
    NSBezierPath::bezierPathWithOvalInRect(rect).fill();
    image.unlockFocus();
    image
}
