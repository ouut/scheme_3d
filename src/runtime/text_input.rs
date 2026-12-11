use std::cell::RefCell;
use std::collections::VecDeque;

#[cfg(not(target_arch = "wasm32"))]
use macroquad::color::Color;
#[cfg(not(target_arch = "wasm32"))]
use macroquad::input::{get_char_pressed, is_key_pressed, KeyCode};
#[cfg(not(target_arch = "wasm32"))]
use macroquad::shapes::{draw_rectangle, draw_rectangle_lines};
#[cfg(not(target_arch = "wasm32"))]
use macroquad::text::draw_text;
#[cfg(not(target_arch = "wasm32"))]
use macroquad::time::get_time;
#[cfg(not(target_arch = "wasm32"))]
use macroquad::window::{screen_height, screen_width};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextInputEventKind {
    Change,
    Submit,
    Cancel,
}

impl TextInputEventKind {
    pub fn as_symbol(self) -> &'static str {
        match self {
            Self::Change => "change",
            Self::Submit => "submit",
            Self::Cancel => "cancel",
        }
    }

    pub fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::Change),
            1 => Some(Self::Submit),
            2 => Some(Self::Cancel),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextInputEvent {
    pub kind: TextInputEventKind,
    pub text: String,
}

#[derive(Default)]
struct TextInputState {
    active: bool,
    placeholder: String,
    buffer: String,
    events: VecDeque<TextInputEvent>,
}

thread_local! {
    static TEXT_INPUT: RefCell<TextInputState> = RefCell::new(TextInputState::default());
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    fn scheme3d_js_text_input_open(
        ph_ptr: *const u8,
        ph_len: usize,
        init_ptr: *const u8,
        init_len: usize,
    );
    fn scheme3d_js_text_input_close();
}

/// Opens the cross-platform text input bar (HTML bottom input bar on web/WASM,
/// built-in Macroquad bottom input bar on desktop).
pub fn open(placeholder: impl Into<String>, initial: impl Into<String>) {
    let placeholder = placeholder.into();
    let initial = initial.into();
    TEXT_INPUT.with(|s| {
        let mut st = s.borrow_mut();
        st.active = true;
        st.placeholder = placeholder.clone();
        st.buffer = initial.clone();
    });
    #[cfg(target_arch = "wasm32")]
    unsafe {
        scheme3d_js_text_input_open(
            placeholder.as_ptr(),
            placeholder.len(),
            initial.as_ptr(),
            initial.len(),
        );
    }
}

/// Closes the cross-platform text input bar and returns focus to the canvas.
pub fn close() {
    TEXT_INPUT.with(|s| {
        s.borrow_mut().active = false;
    });
    #[cfg(target_arch = "wasm32")]
    unsafe {
        scheme3d_js_text_input_close();
    }
}

pub fn is_active() -> bool {
    TEXT_INPUT.with(|s| s.borrow().active)
}

pub fn current_text() -> String {
    TEXT_INPUT.with(|s| s.borrow().buffer.clone())
}

/// Records an incoming text input event (from browser JS or desktop built-in bar).
pub fn push_event(kind: TextInputEventKind, text: String) {
    TEXT_INPUT.with(|s| {
        let mut st = s.borrow_mut();
        match kind {
            TextInputEventKind::Change => {
                st.buffer = text.clone();
            }
            TextInputEventKind::Submit => {
                st.buffer = text.clone();
                st.active = false;
            }
            TextInputEventKind::Cancel => {
                st.active = false;
            }
        }
        st.events.push_back(TextInputEvent { kind, text });
    });
}

/// Drains all queued text input events in FIFO order.
pub fn drain_events() -> Vec<TextInputEvent> {
    TEXT_INPUT.with(|s| s.borrow_mut().events.drain(..).collect())
}

/// Clears state & queued events (useful in tests or hard resets).
pub fn reset() {
    TEXT_INPUT.with(|s| {
        let mut st = s.borrow_mut();
        st.active = false;
        st.placeholder.clear();
        st.buffer.clear();
        st.events.clear();
    });
    #[cfg(target_arch = "wasm32")]
    unsafe {
        scheme3d_js_text_input_close();
    }
}

/// Polls Macroquad keyboard input for the built-in desktop text input bar when active.
#[cfg(not(target_arch = "wasm32"))]
pub fn poll_desktop_input() {
    if !is_active() {
        return;
    }

    let mut changed = false;
    while let Some(ch) = get_char_pressed() {
        if !ch.is_control() {
            TEXT_INPUT.with(|s| s.borrow_mut().buffer.push(ch));
            changed = true;
        }
    }

    if is_key_pressed(KeyCode::Backspace) {
        let popped = TEXT_INPUT.with(|s| s.borrow_mut().buffer.pop().is_some());
        if popped {
            changed = true;
        }
    }

    if changed {
        let text = current_text();
        push_event(TextInputEventKind::Change, text);
    }

    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
        let text = current_text();
        push_event(TextInputEventKind::Submit, text);
        return;
    }

    if is_key_pressed(KeyCode::Escape) {
        let text = current_text();
        push_event(TextInputEventKind::Cancel, text);
    }
}

/// Draws the built-in desktop text input bar at the bottom of the window when active.
#[cfg(not(target_arch = "wasm32"))]
pub fn draw_desktop_overlay() {
    let snapshot = TEXT_INPUT.with(|s| {
        let st = s.borrow();
        if !st.active {
            None
        } else {
            Some((st.placeholder.clone(), st.buffer.clone()))
        }
    });

    let Some((placeholder, buffer)) = snapshot else {
        return;
    };

    let sw = screen_width();
    let sh = screen_height();
    let bar_h = 56.0_f32.min(sh);
    let y = sh - bar_h;

    draw_rectangle(0.0, y, sw, bar_h, Color::new(0.07, 0.09, 0.14, 0.94));
    draw_rectangle_lines(
        10.0,
        y + 8.0,
        (sw - 20.0).max(40.0),
        bar_h - 16.0,
        2.0,
        Color::new(0.35, 0.68, 1.0, 0.95),
    );

    let blink = ((get_time() * 2.0) as i64) % 2 == 0;
    let display = if buffer.is_empty() {
        if blink {
            format!("| {placeholder}")
        } else {
            format!("  {placeholder}")
        }
    } else if blink {
        format!("{buffer}|")
    } else {
        buffer.clone()
    };

    let color = if buffer.is_empty() {
        Color::new(0.58, 0.65, 0.76, 1.0)
    } else {
        Color::new(0.95, 0.97, 1.0, 1.0)
    };

    draw_text(&display, 22.0, y + 35.0, 22.0, color);
    draw_text(
        "[Enter] Submit   [Esc] Cancel",
        (sw - 275.0).max(22.0),
        y + 34.0,
        16.0,
        Color::new(0.62, 0.70, 0.82, 0.9),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_input_session_and_event_queue() {
        reset();
        assert!(!is_active());
        open("Say hi...", "hello");
        assert!(is_active());
        assert_eq!(current_text(), "hello");

        push_event(TextInputEventKind::Change, "hello world".to_string());
        assert!(is_active());
        assert_eq!(current_text(), "hello world");

        push_event(TextInputEventKind::Submit, "hello world".to_string());
        assert!(!is_active());

        let events = drain_events();
        assert_eq!(
            events,
            vec![
                TextInputEvent {
                    kind: TextInputEventKind::Change,
                    text: "hello world".to_string(),
                },
                TextInputEvent {
                    kind: TextInputEventKind::Submit,
                    text: "hello world".to_string(),
                },
            ]
        );
        assert!(drain_events().is_empty());

        open("Prompt", "");
        push_event(TextInputEventKind::Cancel, String::new());
        assert!(!is_active());
        assert_eq!(drain_events()[0].kind, TextInputEventKind::Cancel);
    }
}
