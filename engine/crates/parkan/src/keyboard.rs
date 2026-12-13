//! The window's keys and buttons, as the install's tables name them (`ScanCode.dsc`), and the
//! player's own keys in their folder.

use std::path::Path;

use anyhow::{Context, Result};
use parkan_formats::userdir;
use parkan_world::keys::{ALT, Keys, own};
use winit::event::{MouseButton, MouseScrollDelta};
use winit::keyboard::KeyCode;

/// Every key of the table that a keyboard has, but Esc and F11, which are the engine's own
/// (docs/14-controls.md, "The keys the engine has").
const KEYS: &[(KeyCode, &str)] = {
    use KeyCode as K;
    &[
        (K::Digit1, "SCAN_W_1"),
        (K::Digit2, "SCAN_W_2"),
        (K::Digit3, "SCAN_W_3"),
        (K::Digit4, "SCAN_W_4"),
        (K::Digit5, "SCAN_W_5"),
        (K::Digit6, "SCAN_W_6"),
        (K::Digit7, "SCAN_W_7"),
        (K::Digit8, "SCAN_W_8"),
        (K::Digit9, "SCAN_W_9"),
        (K::Digit0, "SCAN_W_0"),
        (K::Minus, "SCAN_W_SUB"),
        (K::Equal, "SCAN_W_PLUS"),
        (K::Backspace, "SCAN_BS"),
        (K::Tab, "SCAN_TAB"),
        (K::KeyQ, "SCAN_Q"),
        (K::KeyW, "SCAN_W"),
        (K::KeyE, "SCAN_E"),
        (K::KeyR, "SCAN_R"),
        (K::KeyT, "SCAN_T"),
        (K::KeyY, "SCAN_Y"),
        (K::KeyU, "SCAN_U"),
        (K::KeyI, "SCAN_I"),
        (K::KeyO, "SCAN_O"),
        (K::KeyP, "SCAN_P"),
        (K::BracketLeft, "SCAN_LBRACKET"),
        (K::BracketRight, "SCAN_RBRACKET"),
        (K::Enter, "SCAN_W_ENTER"),
        (K::ControlLeft, "SCAN_LCTRL"),
        (K::KeyA, "SCAN_A"),
        (K::KeyS, "SCAN_S"),
        (K::KeyD, "SCAN_D"),
        (K::KeyF, "SCAN_F"),
        (K::KeyG, "SCAN_G"),
        (K::KeyH, "SCAN_H"),
        (K::KeyJ, "SCAN_J"),
        (K::KeyK, "SCAN_K"),
        (K::KeyL, "SCAN_L"),
        (K::Semicolon, "SCAN_SEMIDOT"),
        (K::Quote, "SCAN_QUOTE"),
        (K::Backquote, "SCAN_TILDA"),
        (K::ShiftLeft, "SCAN_LSHIFT"),
        (K::Backslash, "SCAN_BSLASH"),
        (K::KeyZ, "SCAN_Z"),
        (K::KeyX, "SCAN_X"),
        (K::KeyC, "SCAN_C"),
        (K::KeyV, "SCAN_V"),
        (K::KeyB, "SCAN_B"),
        (K::KeyN, "SCAN_N"),
        (K::KeyM, "SCAN_M"),
        (K::Comma, "SCAN_COMMA"),
        (K::Period, "SCAN_DOT"),
        (K::Slash, "SCAN_SLASH"),
        (K::ShiftRight, "SCAN_RSHIFT"),
        (K::NumpadMultiply, "SCAN_G_ASTERISK"),
        (K::Space, "SCAN_BLANK"),
        (K::CapsLock, "SCAN_CAPS"),
        (K::F1, "SCAN_F1"),
        (K::F2, "SCAN_F2"),
        (K::F3, "SCAN_F3"),
        (K::F4, "SCAN_F4"),
        (K::F5, "SCAN_F5"),
        (K::F6, "SCAN_F6"),
        (K::F7, "SCAN_F7"),
        (K::F8, "SCAN_F8"),
        (K::F9, "SCAN_F9"),
        (K::F10, "SCAN_F10"),
        (K::Pause, "SCAN_PAUSE"),
        (K::ScrollLock, "SCAN_SLOCK"),
        (K::Numpad7, "SCAN_G_7"),
        (K::Numpad8, "SCAN_G_8"),
        (K::Numpad9, "SCAN_G_9"),
        (K::NumpadSubtract, "SCAN_G_SUB"),
        (K::Numpad4, "SCAN_G_4"),
        (K::Numpad5, "SCAN_G_5"),
        (K::Numpad6, "SCAN_G_6"),
        (K::NumpadAdd, "SCAN_G_PLUS"),
        (K::Numpad1, "SCAN_G_1"),
        (K::Numpad2, "SCAN_G_2"),
        (K::Numpad3, "SCAN_G_3"),
        (K::Numpad0, "SCAN_G_0"),
        (K::NumpadDecimal, "SCAN_W_DEL"),
        (K::F12, "SCAN_F12"),
        (K::NumpadEnter, "SCAN_G_ENTER"),
        (K::ControlRight, "SCAN_RCTRL"),
        // The arrows and the six keys over them are the table's `SCAN_G_` too.
        (K::Insert, "SCAN_G_INS"),
        (K::Home, "SCAN_G_HOME"),
        (K::PageUp, "SCAN_G_PGUP"),
        (K::Delete, "SCAN_G_DEL"),
        (K::End, "SCAN_G_END"),
        (K::PageDown, "SCAN_G_PGDN"),
        (K::ArrowUp, "SCAN_G_UP"),
        (K::ArrowLeft, "SCAN_G_LEFT"),
        (K::ArrowDown, "SCAN_G_DOWN"),
        (K::ArrowRight, "SCAN_G_RIGHT"),
        (K::NumLock, "SCAN_NUMLOCK"),
        (K::NumpadDivide, "SCAN_G_SLASH"),
        (K::AltLeft, ALT),
        (K::AltRight, ALT),
    ]
};

/// A key as the input tables name it.
pub fn scan_name(code: KeyCode) -> Option<&'static str> {
    KEYS.iter().find(|(k, _)| *k == code).map(|&(_, scan)| scan)
}

/// A mouse button as the input tables name it.
pub fn button_name(button: MouseButton) -> Option<&'static str> {
    match button {
        MouseButton::Left => Some("SCAN_LMOUSE"),
        MouseButton::Right => Some("SCAN_RMOUSE"),
        MouseButton::Middle => Some("SCAN_MMOUSE"),
        _ => None,
    }
}

/// What the wheel has turned that is not a whole step yet.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wheel(f64);

impl Wheel {
    /// The whole steps down `delta` makes: a wheel's lines, or a touchpad's pixels, a row's height
    /// or so to a step.
    pub fn turned(&mut self, delta: MouseScrollDelta) -> isize {
        const PIXELS: f64 = 30.0;
        self.0 += match delta {
            MouseScrollDelta::LineDelta(_, y) => f64::from(y),
            MouseScrollDelta::PixelDelta(at) => at.y / PIXELS,
        };
        let whole = self.0.trunc();
        self.0 -= whole;
        -whole as isize
    }
}

/// The keys a mission is played with: the install's, the second ones and the player's own over
/// both, or with `--game-keys` the install's alone. What is wrong with the player's file is said.
pub fn keys(game: &Path, game_keys: bool) -> Keys {
    if game_keys {
        return Keys::of_the_game(game);
    }
    let keys = Keys::open(game);
    let Some(path) = userdir::resolve(own::FILE).filter(|p| p.exists()) else { return keys };
    let text = match std::fs::read(&path) {
        Ok(data) => String::from_utf8_lossy(&data).into_owned(),
        Err(e) => {
            eprintln!("cannot read {}: {e}", path.display());
            return keys;
        }
    };
    let (keys, wrong) = keys.with_own(&text);
    const SAID: usize = 10;
    for why in wrong.iter().take(SAID) {
        eprintln!("{}, {why}", path.display());
    }
    if wrong.len() > SAID {
        eprintln!("{}: and {} more", path.display(), wrong.len() - SAID);
    }
    keys
}

/// Keep the player's own of `keys` in their folder, or with none take the file away.
pub fn keep(keys: &Keys) -> Result<()> {
    let path = userdir::resolve(own::FILE).context("the system names no folder to keep it in")?;
    if !keys.has_own() {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(e).with_context(|| format!("cannot remove {}", path.display()))
            }
            _ => Ok(()),
        };
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, keys.own_text()).with_context(|| format!("cannot write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_steps_by_whole_lines_and_a_touchpad_adds_up_to_them() {
        let mut wheel = Wheel::default();
        assert_eq!(wheel.turned(MouseScrollDelta::LineDelta(0.0, -1.0)), 1);
        let drag = MouseScrollDelta::PixelDelta(winit::dpi::PhysicalPosition::new(0.0, 12.0));
        assert_eq!([0; 5].map(|_| wheel.turned(drag)), [0, 0, -1, 0, -1]);
    }
    use parkan_world::keys::KEYS as BINDABLE;

    #[test]
    fn every_key_a_command_can_have_is_on_the_keyboard_or_the_mouse_and_no_other() {
        let buttons = [MouseButton::Left, MouseButton::Right, MouseButton::Middle].map(button_name);
        let ours = KEYS.iter().map(|&(_, scan)| scan).chain(buttons.into_iter().flatten());
        let mut ours: Vec<&str> = ours.collect();
        let mut theirs: Vec<&str> = BINDABLE.iter().map(|&(scan, _)| scan).collect();
        ours.sort_unstable();
        ours.dedup();
        theirs.sort_unstable();
        assert_eq!(ours, theirs);
    }
}
