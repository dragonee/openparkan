//! The window, apart from what is drawn in it: fullscreen, and the keys that switch it.

use std::sync::Arc;

use winit::event::{ElementState, WindowEvent};
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowAttributes};

/// How the window opens.
pub struct Opening {
    pub fullscreen: bool,
}

impl Opening {
    pub fn attributes(&self) -> WindowAttributes {
        Window::default_attributes().with_fullscreen(self.fullscreen.then_some(BORDERLESS))
    }
}

/// The whole of the monitor the window is on, at the size that monitor is at.
const BORDERLESS: Fullscreen = Fullscreen::Borderless(None);

/// What the program makes of an event of its window before the menus or a mission hear it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Fullscreen is asked for, or the window back.
    Switch,
    /// Part of what asked for it: nobody else's.
    Taken,
}

/// An open window.
pub struct Desk {
    window: Arc<Window>,
    keys: SwitchKeys,
}

impl Desk {
    pub fn new(window: Arc<Window>) -> Desk {
        Desk { window, keys: SwitchKeys { mac: cfg!(target_os = "macos"), ..Default::default() } }
    }

    /// An event of the window; `None` for what is left to the menus or the mission.
    pub fn hear(&mut self, event: &WindowEvent) -> Option<Heard> {
        match event {
            WindowEvent::ModifiersChanged(modifiers) => {
                self.keys.held = modifiers.state();
                None
            }
            WindowEvent::Focused(false) => {
                self.keys.taken = None;
                None
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else { return None };
                self.keys.key(code, event.state == ElementState::Pressed, event.repeat)
            }
            _ => None,
        }
    }

    pub fn fullscreen(&self) -> bool {
        self.window.fullscreen().is_some()
    }

    /// Into fullscreen, or back out of it, whichever way the window came to be as it is: a Mac's
    /// has a button of its own. Returns whether it is fullscreen from now on.
    pub fn switch(&mut self) -> bool {
        let on = !self.fullscreen();
        self.window.set_fullscreen(on.then_some(BORDERLESS));
        on
    }
}

/// The keys that switch fullscreen: Alt+Enter everywhere, and the system's own, F11 on Windows
/// and Linux and Ctrl+Cmd+F on a Mac, where F11 is the desktop's. The game's tables bind neither.
#[derive(Default)]
struct SwitchKeys {
    mac: bool,
    held: ModifiersState,
    /// The key that asked, until it comes up.
    taken: Option<KeyCode>,
}

impl SwitchKeys {
    fn key(&mut self, code: KeyCode, pressed: bool, repeat: bool) -> Option<Heard> {
        if self.taken == Some(code) && (repeat || !pressed) {
            if !pressed {
                self.taken = None;
            }
            return Some(Heard::Taken);
        }
        if !pressed || repeat || !self.asks(code) {
            return None;
        }
        self.taken = Some(code);
        Some(Heard::Switch)
    }

    fn asks(&self, code: KeyCode) -> bool {
        let held = self.held;
        match code {
            // AltGr, which some keyboards have for the right Alt, comes with Ctrl.
            KeyCode::Enter | KeyCode::NumpadEnter => held.alt_key() && !held.super_key(),
            KeyCode::F11 => !self.mac && !held.intersects(ModifiersState::ALT | ModifiersState::SUPER),
            KeyCode::KeyF => self.mac && held == ModifiersState::CONTROL | ModifiersState::SUPER,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOWN: (bool, bool) = (true, false);
    const REPEAT: (bool, bool) = (true, true);
    const UP: (bool, bool) = (false, false);

    /// What each of `keys` is taken for with `held` down.
    fn heard(mac: bool, held: ModifiersState, keys: &[(KeyCode, (bool, bool))]) -> Vec<Option<Heard>> {
        let mut switch = SwitchKeys { mac, held, taken: None };
        keys.iter().map(|&(code, (pressed, repeat))| switch.key(code, pressed, repeat)).collect()
    }

    #[test]
    fn alt_and_enter_switch_once_and_nobody_hears_that_enter() {
        use Heard::{Switch, Taken};
        for enter in [KeyCode::Enter, KeyCode::NumpadEnter] {
            for mac in [false, true] {
                let keys = [(enter, DOWN), (enter, REPEAT), (enter, REPEAT), (enter, UP), (enter, DOWN)];
                let expected = [Some(Switch), Some(Taken), Some(Taken), Some(Taken), Some(Switch)];
                assert_eq!(heard(mac, ModifiersState::ALT, &keys), expected);
            }
        }
        // Alone it is the menus' and the game's, its repeats and its up too.
        let keys = [(KeyCode::Enter, DOWN), (KeyCode::Enter, REPEAT), (KeyCode::Enter, UP)];
        assert_eq!(heard(false, ModifiersState::empty(), &keys), [None; 3]);
        // Held from before Alt went down, it asks for nothing.
        let mut switch = SwitchKeys::default();
        assert_eq!(switch.key(KeyCode::Enter, true, false), None);
        switch.held = ModifiersState::ALT;
        assert_eq!(switch.key(KeyCode::Enter, true, true), None);
        assert_eq!(switch.key(KeyCode::Enter, false, false), None);
    }

    /// Alt let go first leaves Enter's up the switch's still, and an up that never came, as the
    /// system can keep it, does not cost the next press.
    #[test]
    fn the_key_that_switched_is_taken_to_its_up_and_no_further() {
        let mut switch = SwitchKeys { held: ModifiersState::ALT, ..Default::default() };
        assert_eq!(switch.key(KeyCode::Enter, true, false), Some(Heard::Switch));
        switch.held = ModifiersState::empty();
        assert_eq!(switch.key(KeyCode::Enter, true, true), Some(Heard::Taken));
        assert_eq!(switch.key(KeyCode::KeyW, true, false), None, "another key goes on its way");
        assert_eq!(switch.key(KeyCode::Enter, true, false), None, "its up was lost: pressed again");
    }

    #[test]
    fn each_system_has_its_own_key_beside_it() {
        let mac = ModifiersState::CONTROL | ModifiersState::SUPER;
        let switches = |on_mac, held, code| heard(on_mac, held, &[(code, DOWN)]) == [Some(Heard::Switch)];
        assert!(switches(false, ModifiersState::empty(), KeyCode::F11));
        assert!(!switches(true, ModifiersState::empty(), KeyCode::F11), "which shows a Mac's desktop");
        assert!(switches(true, mac, KeyCode::KeyF));
        assert!(!switches(false, mac, KeyCode::KeyF));
        assert!(!switches(true, ModifiersState::empty(), KeyCode::KeyF), "F sinks a flyer");
    }
}
