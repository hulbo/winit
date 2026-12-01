//! Guards for the pointer fixes this branch carries on top of winit 0.30.13.
//!
//! Each test checks that a fix is still in the source, or runs its policy where that is plain
//! Rust, and fails if a rebase drops it. When a winit release carries an equivalent fix, drop the
//! patch together with its test.

use std::path::Path;

fn source(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/platform_impl").join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()))
}

/// The text after `start`, up to the first `end`.
fn section<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let (_, rest) = text.split_once(start).unwrap_or_else(|| panic!("`{start}` not found"));
    rest.split_once(end).map_or(rest, |(body, _)| body)
}

#[test]
fn macos_title_bar_drags_reach_the_app() {
    // NSView answers YES to `mouseDownCanMoveWindow` for a view that isn't opaque. With a
    // transparent title bar over a full-size content view, AppKit then moved the window for any
    // drag that began in the title-bar band, before the app saw it, so tabs drawn there could not
    // be dragged. The view answers with the window's `movable_by_window_background` (NO unless
    // asked); apps move the window from their own title bar with `drag_window`
    // (storytold/pdfcraft#2347).
    let view = source("macos/view.rs");
    let method = section(&view, "#[method(mouseDownCanMoveWindow)]", "\n        }\n");
    assert!(
        method.contains("self.ivars().movable_by_window_background"),
        "mouseDownCanMoveWindow doesn't follow the window's setting"
    );
    let delegate = source("macos/window_delegate.rs");
    assert!(
        delegate.contains("attrs.platform_specific.movable_by_window_background,"),
        "the view isn't given the window's setting"
    );
}

// The scroll-phase policy is plain Rust over winit's own `TouchPhase`, so its tests run here. It
// and the Android mouse policy (`mouse`) name winit's types as `crate::event`.
#[allow(unused_imports)]
mod event {
    pub use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase};
}
#[cfg(wayland_platform)]
#[path = "../src/platform_impl/linux/wayland/seat/pointer/scroll.rs"]
mod scroll;

#[test]
fn wayland_pixel_wheels_report_moved() {
    // winit 0.30.13 starts a finger gesture (`TouchPhase::Started`) for any axis event without
    // discrete steps, and only `axis_stop` ends it, which wheels need not send. A wheel, wheel tilt
    // or continuous source reporting only pixel deltas then left a gesture open, and egui
    // kept the modifiers it started with: Ctrl zoom stayed on after Ctrl was released. Such events
    // report `Moved`, under the rules `scroll::phase` tests (storytold/pdfcraft#1569).
    let pointer = source("linux/wayland/seat/pointer/mod.rs");
    let axis = section(&pointer, "PointerEventKind::Axis {", "pointer_data.phase = phase;");
    assert!(
        axis.contains("let phase = scroll::phase("),
        "axis events don't take their phase from the scroll source"
    );
}

// The Android mouse policy is plain Rust over winit's own event types, so its tests run here.
#[path = "../src/platform_impl/android/mouse.rs"]
mod mouse;

#[test]
fn android_mice_are_a_pcs() {
    // winit 0.30.13 sends every Android pointer as a touch and drops hovering, wheels and buttons
    // ("TODO mouse events"), so a mouse (Samsung DeX, a tablet's) scrolled the page as it dragged
    // and had no wheel, right button or hover. A mouse's events are the cursor's, its buttons and
    // its wheel, under the rules `mouse` tests; fingers and pens stay touches.
    let android = source("android/mod.rs");
    let input = section(&android, "fn handle_input_event<F>(", "\n    pub fn run<F>(");
    assert!(
        input.contains("InputEvent::MotionEvent(motion_event) if self.is_mouse(motion_event) =>"),
        "a mouse's motion events aren't told from touches"
    );
    for event in ["CursorEntered", "CursorLeft", "CursorMoved", "MouseWheel", "MouseInput"] {
        assert!(input.contains(&format!("event::WindowEvent::{event}")), "no {event} on Android");
    }
    // A touchpad's click (a mouse source's finger holding a button) is a mouse's press too.
    let press = section(&android, "fn press_is_mouse(", "
}
");
    assert!(press.contains("Some(ToolType::Finger) =>"), "a touchpad's click is a touch");
    // Key and pointer events carry the modifier keys' meta state.
    assert!(
        input.matches("self.update_modifiers(keycodes::to_modifiers(").count() >= 3,
        "Android's meta state doesn't become ModifiersChanged"
    );
}

#[test]
fn android_mouse_buttons_follow_the_button_state() {
    use mouse::{changes, held, wheel, Buttons, PRIMARY, SECONDARY, TERTIARY};
    use winit::event::{ElementState::*, MouseButton, MouseScrollDelta};

    // A right click: `HoverExit` and `Down` hold the secondary button, `ButtonPress` too,
    // `ButtonRelease` and `Up` none, and the hover starts again.
    let exit = held(0, Buttons::Kept);
    assert_eq!(exit, 0);
    let down = held(exit, Buttons::Down(SECONDARY));
    assert_eq!(changes(exit, down).collect::<Vec<_>>(), [(Pressed, MouseButton::Right)]);
    let press = held(down, Buttons::Held(SECONDARY));
    assert_eq!(changes(down, press).count(), 0);
    let release = held(press, Buttons::Held(0));
    assert_eq!(changes(press, release).collect::<Vec<_>>(), [(Released, MouseButton::Right)]);
    assert_eq!(held(release, Buttons::Held(0)), 0);

    // An injected press without buttons (`adb shell input mouse tap`) is the primary button's, and
    // its moves keep it held until it is released.
    let tap = held(0, Buttons::Down(0));
    assert_eq!(tap, PRIMARY);
    assert_eq!(held(tap, Buttons::Kept), PRIMARY);
    assert_eq!(
        changes(tap, held(tap, Buttons::Held(0))).collect::<Vec<_>>(),
        [(Released, MouseButton::Left)]
    );

    // A second button during a drag, then a cancelled press; the stylus buttons are a pen's.
    let both = held(PRIMARY, Buttons::Held(PRIMARY | TERTIARY | 32 | 64));
    assert_eq!(both, PRIMARY | TERTIARY);
    assert_eq!(changes(PRIMARY, both).collect::<Vec<_>>(), [(Pressed, MouseButton::Middle)]);
    assert_eq!(
        changes(both, held(both, Buttons::Cancelled)).collect::<Vec<_>>(),
        [(Released, MouseButton::Left), (Released, MouseButton::Middle)]
    );

    // The back and forward buttons are keys (`KEYCODE_BACK`, `KEYCODE_FORWARD`), not winit's.
    assert_eq!(held(0, Buttons::Held(8 | 16)), 0);
    assert_eq!(held(0, Buttons::Down(8)), 0);

    // Wheels: away from the user scrolls up (content down, positive), right moves the content left.
    assert_eq!(wheel(0.0, 1.0), MouseScrollDelta::LineDelta(-0.0, 1.0));
    assert_eq!(wheel(1.0, 0.0), MouseScrollDelta::LineDelta(-1.0, 0.0));
}
