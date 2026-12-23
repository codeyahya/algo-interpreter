//! Allocation-light, frame-scoped keyboard and mouse state independent of window creation.
use std::collections::VecDeque;
use winit::{
    event::{ElementState, MouseButton, MouseScrollDelta},
    keyboard::{KeyCode, PhysicalKey},
};

const KEY_CAP: usize = 512;
const MOUSE_CAP: usize = 16;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum Cursor {
    Default = 0,
    Pointer = 1,
    Text = 2,
    Crosshair = 3,
    Grab = 4,
    ResizeHorizontal = 5,
    ResizeVertical = 6,
}
#[derive(Debug, Clone)]
pub struct InputState {
    keys: [bool; KEY_CAP],
    key_pressed: [bool; KEY_CAP],
    key_released: [bool; KEY_CAP],
    mouse: [bool; MOUSE_CAP],
    mouse_pressed: [bool; MOUSE_CAP],
    mouse_released: [bool; MOUSE_CAP],
    key_queue: VecDeque<i64>,
    char_queue: VecDeque<i64>,
    mouse_x: f64,
    mouse_y: f64,
    wheel: f64,
    cursor_inside: bool,
    cursor_hidden: bool,
    cursor: Cursor,
    pending_position: Option<(f64, f64)>,
}
pub type SharedInput = std::rc::Rc<std::cell::RefCell<InputState>>;
impl Default for InputState {
    fn default() -> Self {
        Self {
            keys: [false; KEY_CAP],
            key_pressed: [false; KEY_CAP],
            key_released: [false; KEY_CAP],
            mouse: [false; MOUSE_CAP],
            mouse_pressed: [false; MOUSE_CAP],
            mouse_released: [false; MOUSE_CAP],
            key_queue: VecDeque::new(),
            char_queue: VecDeque::new(),
            mouse_x: 0.,
            mouse_y: 0.,
            wheel: 0.,
            cursor_inside: false,
            cursor_hidden: false,
            cursor: Cursor::Default,
            pending_position: None,
        }
    }
}
impl InputState {
    pub fn key_down(&self, key: i64) -> bool {
        index(key, KEY_CAP).is_some_and(|i| self.keys[i])
    }
    pub fn key_pressed(&self, key: i64) -> bool {
        index(key, KEY_CAP).is_some_and(|i| self.key_pressed[i])
    }
    pub fn key_released(&self, key: i64) -> bool {
        index(key, KEY_CAP).is_some_and(|i| self.key_released[i])
    }
    pub fn mouse_down(&self, key: i64) -> bool {
        index(key, MOUSE_CAP).is_some_and(|i| self.mouse[i])
    }
    pub fn mouse_pressed(&self, key: i64) -> bool {
        index(key, MOUSE_CAP).is_some_and(|i| self.mouse_pressed[i])
    }
    pub fn mouse_released(&self, key: i64) -> bool {
        index(key, MOUSE_CAP).is_some_and(|i| self.mouse_released[i])
    }
    pub fn mouse_position(&self) -> (f64, f64) {
        (self.mouse_x, self.mouse_y)
    }
    pub fn wheel(&self) -> f64 {
        self.wheel
    }
    pub fn is_cursor_hidden(&self) -> bool {
        self.cursor_hidden
    }
    pub fn is_cursor_inside(&self) -> bool {
        self.cursor_inside
    }
    pub fn set_cursor(&mut self, cursor: Cursor) {
        self.cursor = cursor
    }
    pub fn cursor(&self) -> Cursor {
        self.cursor
    }
    pub fn set_hidden(&mut self, hidden: bool) {
        self.cursor_hidden = hidden
    }
    pub fn set_position(&mut self, x: f64, y: f64) {
        self.pending_position = Some((x, y));
        self.mouse_x = x;
        self.mouse_y = y;
        self.cursor_inside = true
    }
    pub fn take_pending_position(&mut self) -> Option<(f64, f64)> {
        self.pending_position.take()
    }
    pub fn pop_key(&mut self) -> i64 {
        self.key_queue.pop_front().unwrap_or(0)
    }
    pub fn pop_char(&mut self) -> i64 {
        self.char_queue.pop_front().unwrap_or(0)
    }
    pub fn key_event(&mut self, key: i64, state: ElementState, repeat: bool) {
        let Some(i) = index(key, KEY_CAP) else { return };
        match state {
            ElementState::Pressed => {
                if !self.keys[i] {
                    self.keys[i] = true;
                    self.key_pressed[i] = true;
                    if !repeat {
                        self.key_queue.push_back(key)
                    }
                }
            }
            ElementState::Released => {
                if self.keys[i] {
                    self.keys[i] = false;
                    self.key_released[i] = true
                }
            }
        }
    }
    pub fn text(&mut self, text: &str) {
        self.char_queue.extend(text.chars().map(|c| c as i64));
    }
    pub fn mouse_button(&mut self, button: i64, state: ElementState) {
        let Some(i) = index(button, MOUSE_CAP) else {
            return;
        };
        match state {
            ElementState::Pressed => {
                if !self.mouse[i] {
                    self.mouse[i] = true;
                    self.mouse_pressed[i] = true
                }
            }
            ElementState::Released => {
                if self.mouse[i] {
                    self.mouse[i] = false;
                    self.mouse_released[i] = true
                }
            }
        }
    }
    pub fn cursor_moved(&mut self, x: f64, y: f64) {
        if x.is_finite() && y.is_finite() {
            self.mouse_x = x;
            self.mouse_y = y
        }
    }
    pub fn cursor_entered(&mut self, inside: bool) {
        self.cursor_inside = inside
    }
    pub fn wheel_event(&mut self, delta: MouseScrollDelta, scale: f64) {
        let y = match delta {
            MouseScrollDelta::LineDelta(_, y) => y as f64,
            MouseScrollDelta::PixelDelta(p) => p.y / (100.0 * scale.max(0.01)),
        };
        if y.is_finite() {
            self.wheel += y
        }
    }
    pub fn focus_lost(&mut self) {
        for i in 0..KEY_CAP {
            if self.keys[i] {
                self.keys[i] = false;
                self.key_released[i] = true
            }
        }
        for i in 0..MOUSE_CAP {
            if self.mouse[i] {
                self.mouse[i] = false;
                self.mouse_released[i] = true
            }
        }
        self.cursor_inside = false;
    }
    /// Clear edge and wheel values after Draw; events arriving before the next frame remain visible.
    pub fn end_frame(&mut self) {
        self.key_pressed.fill(false);
        self.key_released.fill(false);
        self.mouse_pressed.fill(false);
        self.mouse_released.fill(false);
        self.wheel = 0.;
    }
}
fn index(id: i64, cap: usize) -> Option<usize> {
    usize::try_from(id).ok().filter(|i| *i < cap)
}
pub fn key_id(key: PhysicalKey) -> Option<i64> {
    let PhysicalKey::Code(code) = key else {
        return None;
    };
    let id = match code {
        KeyCode::KeyA => 65,
        KeyCode::KeyB => 66,
        KeyCode::KeyC => 67,
        KeyCode::KeyD => 68,
        KeyCode::KeyE => 69,
        KeyCode::KeyF => 70,
        KeyCode::KeyG => 71,
        KeyCode::KeyH => 72,
        KeyCode::KeyI => 73,
        KeyCode::KeyJ => 74,
        KeyCode::KeyK => 75,
        KeyCode::KeyL => 76,
        KeyCode::KeyM => 77,
        KeyCode::KeyN => 78,
        KeyCode::KeyO => 79,
        KeyCode::KeyP => 80,
        KeyCode::KeyQ => 81,
        KeyCode::KeyR => 82,
        KeyCode::KeyS => 83,
        KeyCode::KeyT => 84,
        KeyCode::KeyU => 85,
        KeyCode::KeyV => 86,
        KeyCode::KeyW => 87,
        KeyCode::KeyX => 88,
        KeyCode::KeyY => 89,
        KeyCode::KeyZ => 90,
        KeyCode::Digit0 => 48,
        KeyCode::Digit1 => 49,
        KeyCode::Digit2 => 50,
        KeyCode::Digit3 => 51,
        KeyCode::Digit4 => 52,
        KeyCode::Digit5 => 53,
        KeyCode::Digit6 => 54,
        KeyCode::Digit7 => 55,
        KeyCode::Digit8 => 56,
        KeyCode::Digit9 => 57,
        KeyCode::Space => 32,
        KeyCode::Escape => 256,
        KeyCode::Enter => 257,
        KeyCode::Tab => 258,
        KeyCode::Backspace => 259,
        KeyCode::ArrowLeft => 260,
        KeyCode::ArrowRight => 261,
        KeyCode::ArrowUp => 262,
        KeyCode::ArrowDown => 263,
        KeyCode::ShiftLeft | KeyCode::ShiftRight => 264,
        KeyCode::ControlLeft | KeyCode::ControlRight => 265,
        KeyCode::AltLeft | KeyCode::AltRight => 266,
        KeyCode::F1 => 280,
        KeyCode::F2 => 281,
        KeyCode::F3 => 282,
        KeyCode::F4 => 283,
        KeyCode::F5 => 284,
        KeyCode::F6 => 285,
        KeyCode::F7 => 286,
        KeyCode::F8 => 287,
        KeyCode::F9 => 288,
        KeyCode::F10 => 289,
        KeyCode::F11 => 290,
        KeyCode::F12 => 291,
        KeyCode::Insert => 292,
        KeyCode::Delete => 293,
        KeyCode::Home => 294,
        KeyCode::End => 295,
        KeyCode::PageUp => 296,
        KeyCode::PageDown => 297,
        KeyCode::CapsLock => 298,
        KeyCode::Minus => 300,
        KeyCode::Equal => 301,
        KeyCode::BracketLeft => 302,
        KeyCode::BracketRight => 303,
        KeyCode::Backslash => 304,
        KeyCode::Semicolon => 305,
        KeyCode::Quote => 306,
        KeyCode::Backquote => 307,
        KeyCode::Comma => 308,
        KeyCode::Period => 309,
        KeyCode::Slash => 310,
        KeyCode::Numpad0 => 320,
        KeyCode::Numpad1 => 321,
        KeyCode::Numpad2 => 322,
        KeyCode::Numpad3 => 323,
        KeyCode::Numpad4 => 324,
        KeyCode::Numpad5 => 325,
        KeyCode::Numpad6 => 326,
        KeyCode::Numpad7 => 327,
        KeyCode::Numpad8 => 328,
        KeyCode::Numpad9 => 329,
        _ => return None,
    };
    Some(id)
}
pub fn mouse_id(button: MouseButton) -> Option<i64> {
    match button {
        MouseButton::Left => Some(0),
        MouseButton::Right => Some(1),
        MouseButton::Middle => Some(2),
        MouseButton::Back => Some(3),
        MouseButton::Forward => Some(4),
        MouseButton::Other(n) if (n as usize) < MOUSE_CAP - 5 => Some(n as i64 + 5),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn key_transitions_holds_repeats_and_simultaneous_keys() {
        let mut s = InputState::default();
        s.key_event(65, ElementState::Pressed, false);
        s.key_event(65, ElementState::Pressed, true);
        s.key_event(66, ElementState::Pressed, false);
        assert!(s.key_down(65) && s.key_down(66));
        assert!(s.key_pressed(65) && s.key_pressed(66));
        assert_eq!(s.pop_key(), 65);
        assert_eq!(s.pop_key(), 66);
        assert_eq!(s.pop_key(), 0);
        s.end_frame();
        assert!(!s.key_pressed(65));
        s.key_event(65, ElementState::Released, false);
        assert!(s.key_released(65));
        assert!(s.key_down(66));
    }
    #[test]
    fn focus_loss_releases_all_held_keys_and_buttons() {
        let mut s = InputState::default();
        s.key_event(65, ElementState::Pressed, false);
        s.mouse_button(0, ElementState::Pressed);
        s.focus_lost();
        assert!(!s.key_down(65) && s.key_released(65));
        assert!(!s.mouse_down(0) && s.mouse_released(0));
    }
    #[test]
    fn unicode_characters_queue_and_pop_without_loss() {
        let mut s = InputState::default();
        s.text("Aé🙂");
        assert_eq!(s.pop_char(), 65);
        assert_eq!(s.pop_char(), 'é' as i64);
        assert_eq!(s.pop_char(), '🙂' as i64);
        assert_eq!(s.pop_char(), 0);
    }
    #[test]
    fn mouse_edges_position_wheel_and_frame_reset() {
        let mut s = InputState::default();
        s.mouse_button(1, ElementState::Pressed);
        s.mouse_button(1, ElementState::Pressed);
        s.cursor_moved(12.5, 40.);
        s.wheel_event(MouseScrollDelta::LineDelta(0., 1.), 1.);
        s.wheel_event(MouseScrollDelta::LineDelta(0., -0.25), 1.);
        assert!(s.mouse_down(1) && s.mouse_pressed(1));
        assert_eq!(s.mouse_position(), (12.5, 40.));
        assert_eq!(s.wheel(), 0.75);
        s.end_frame();
        assert!(!s.mouse_pressed(1));
        assert_eq!(s.wheel(), 0.);
        s.mouse_button(1, ElementState::Released);
        assert!(s.mouse_released(1));
    }
    #[test]
    fn invalid_ids_and_cursor_state_are_safe() {
        let mut s = InputState::default();
        assert!(!s.key_down(-1));
        assert!(!s.mouse_pressed(999));
        s.set_cursor(Cursor::Grab);
        s.set_hidden(true);
        assert_eq!(s.cursor(), Cursor::Grab);
        assert!(s.is_cursor_hidden());
        s.cursor_entered(true);
        assert!(s.is_cursor_inside());
    }
    #[test]
    fn key_identifiers_and_extra_buttons_are_stable() {
        assert_eq!(key_id(PhysicalKey::Code(KeyCode::KeyA)), Some(65));
        assert_eq!(key_id(PhysicalKey::Code(KeyCode::ArrowLeft)), Some(260));
        assert_eq!(mouse_id(MouseButton::Left), Some(0));
        assert_eq!(mouse_id(MouseButton::Other(0)), Some(5));
    }
    #[test]
    fn pixel_wheel_is_converted_to_logical_lines_at_hidpi_scale() {
        let mut s = InputState::default();
        s.wheel_event(
            MouseScrollDelta::PixelDelta(winit::dpi::PhysicalPosition::new(0., 200.)),
            2.,
        );
        assert_eq!(s.wheel(), 1.);
    }
}
