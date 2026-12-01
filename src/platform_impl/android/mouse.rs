//! Android mouse policy: which buttons a mouse's motion event holds and how its wheel turns, plain
//! Rust over the NDK's button bits, shared with the regression tests (`tests/pointer_patches.rs`).

use crate::event::{ElementState, MouseButton, MouseScrollDelta};

/// `AMOTION_EVENT_BUTTON_PRIMARY`.
pub(crate) const PRIMARY: u32 = 1 << 0;
/// `AMOTION_EVENT_BUTTON_SECONDARY`.
pub(crate) const SECONDARY: u32 = 1 << 1;
/// `AMOTION_EVENT_BUTTON_TERTIARY`.
pub(crate) const TERTIARY: u32 = 1 << 2;

/// The buttons reported as winit's, in the order their changes are sent. Android sends a mouse's
/// back and forward buttons as `KEYCODE_BACK` and `KEYCODE_FORWARD` keys (winit's `BrowserBack`,
/// `BrowserForward`), not in the button state (Android 16 at least), so they are left to the keys;
/// the stylus buttons are a pen's.
const BUTTONS: [(u32, MouseButton); 3] = [
    (PRIMARY, MouseButton::Left),
    (SECONDARY, MouseButton::Right),
    (TERTIARY, MouseButton::Middle),
];

/// What a mouse's motion event says of its buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Buttons {
    /// A press begins (`ACTION_DOWN`) with the buttons the event holds.
    Down(u32),
    /// The event holds these buttons: a button goes down or up (`ACTION_BUTTON_PRESS`,
    /// `ACTION_BUTTON_RELEASE`), the press ends (`ACTION_UP`) or the mouse hovers
    /// (`ACTION_HOVER_ENTER`, `ACTION_HOVER_MOVE`: none of winit's).
    Held(u32),
    /// The mouse keeps the buttons it held: it moves (`ACTION_MOVE`, which injected presses send
    /// without buttons) or the hover ends (`ACTION_HOVER_EXIT`, as the mouse leaves or with the
    /// press's buttons as a press begins).
    Kept,
    /// The press is cancelled (`ACTION_CANCEL`): no button is held.
    Cancelled,
}

/// The buttons held after an event, from those held before it.
///
/// A press without any button is the primary button's: `adb shell input mouse tap` and other
/// injected events carry no button state. (A mouse's own press always holds the primary, secondary
/// or tertiary button: Android starts no press for the others.)
pub(crate) fn held(before: u32, buttons: Buttons) -> u32 {
    let mapped = BUTTONS.iter().fold(0, |all, (bit, _)| all | bit);
    match buttons {
        Buttons::Down(0) => PRIMARY,
        Buttons::Down(state) | Buttons::Held(state) => state & mapped,
        Buttons::Kept => before,
        Buttons::Cancelled => 0,
    }
}

/// The buttons that went down or up between `before` and `after`.
pub(crate) fn changes(
    before: u32,
    after: u32,
) -> impl Iterator<Item = (ElementState, MouseButton)> {
    BUTTONS.into_iter().filter_map(move |(bit, button)| {
        match (before & bit != 0, after & bit != 0) {
            (false, true) => Some((ElementState::Pressed, button)),
            (true, false) => Some((ElementState::Released, button)),
            _ => None,
        }
    })
}

/// A wheel's turn (`AXIS_HSCROLL`, `AXIS_VSCROLL`) as winit's lines. Android's vertical axis is
/// positive for a wheel turned away from the user, winit's too (the content moves down); its
/// horizontal axis is positive to the right, where winit's content moves left (negative, as on
/// Windows).
pub(crate) fn wheel(hscroll: f32, vscroll: f32) -> MouseScrollDelta {
    MouseScrollDelta::LineDelta(-hscroll, vscroll)
}
