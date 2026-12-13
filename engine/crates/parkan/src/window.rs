//! The window, apart from what is drawn in it: its size and its place, its icon, fullscreen and
//! the keys that switch it, whether the mouse is kept in it, and how often it is drawn.
//!
//! Sizes are in the system's own units, which a display of high density has several pixels to: so
//! a window is as large to the eye on any.

use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};
use winit::monitor::MonitorHandle;
use winit::window::{Fullscreen, Window, WindowAttributes};

use crate::mouse::{Hold, Mouse, OfWindow};

/// A width and a height.
pub type Size = (u32, u32);

/// The sizes a window is given, each of more area than the one before.
pub const SIZES: [Size; 14] = [
    (640, 480),
    (800, 600),
    (1024, 768),
    (1280, 720),
    (1152, 864),
    (1366, 768),
    (1280, 960),
    (1600, 900),
    (1600, 1200),
    (1920, 1080),
    (1920, 1200),
    (2560, 1440),
    (2560, 1600),
    (3840, 2160),
];

/// The smallest a window goes: the game's 640 × 480 layout at a unit to a unit, under which its
/// letters cannot be read.
const LEAST: Size = SIZES[0];

/// The most of the screen, each way, that a window takes before the player has sized it.
const FIRST_SHARE: f64 = 0.8;

/// What a window nobody is at waits from one frame to the next, as long as the game sleeps in
/// place of drawing one then (`iron3d.dll:0x1005ed55`), and what one waits that is being worked
/// with nothing of it to be seen, whose frames no screen holds back.
const IDLE: Duration = Duration::from_millis(100);
const UNSEEN: Duration = Duration::from_millis(16);

/// The whole of the monitor the window is on, at the size that monitor is at.
const BORDERLESS: Fullscreen = Fullscreen::Borderless(None);

/// How the window opens.
pub struct Opening {
    pub fullscreen: bool,
    /// The size the player left it at.
    pub size: Option<Size>,
    /// Somebody is at the mouse and the keyboard, and not the command line.
    pub attended: bool,
}

impl Opening {
    /// The window, in the middle of the system's first monitor.
    pub fn open(&self, event_loop: &ActiveEventLoop, title: &str) -> Result<(Arc<Window>, Desk)> {
        let monitor = event_loop.primary_monitor().or_else(|| event_loop.available_monitors().next());
        let monitor = monitor.as_ref().map(Place::of);
        let size = opens_at(monitor.map(|m| m.size), self.size);
        let mut attributes = with_icon(Window::default_attributes())
            .with_title(title)
            .with_inner_size(logical(size))
            .with_min_inner_size(logical(LEAST))
            .with_fullscreen(self.fullscreen.then_some(BORDERLESS));
        if let Some(monitor) = monitor {
            attributes = attributes.with_position(monitor.middle(size));
        }
        let window = Arc::new(event_loop.create_window(attributes)?);
        let desk = Desk {
            mouse: Mouse::new(OfWindow::new(window.clone(), event_loop)),
            window: Some(window.clone()),
            kept: (self.fullscreen, size),
            settling: self.fullscreen,
            attended: self.attended,
            ..Desk::none(size)
        };
        Ok((window, desk))
    }
}

/// The size a window opens at on a screen of `screen`: the one it was `left` at, if the screen has
/// room for that, else the largest of [`SIZES`] that leaves some of the screen free.
fn opens_at(screen: Option<Size>, left: Option<Size>) -> Size {
    let fits = |(w, h): Size, share: f64| {
        // Not every Wayland names its monitors before there is a window.
        let (width, height) = screen.unwrap_or((1600, 900));
        f64::from(w) <= f64::from(width) * share && f64::from(h) <= f64::from(height) * share
    };
    let left = left.map(|(w, h)| (w.max(LEAST.0), h.max(LEAST.1)));
    let first = || SIZES.into_iter().rev().find(|&s| fits(s, FIRST_SHARE));
    left.filter(|&s| fits(s, 1.0)).or_else(first).unwrap_or(LEAST)
}

fn logical((width, height): Size) -> LogicalSize<u32> {
    LogicalSize::new(width, height)
}

/// Where a monitor is among the others, and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    at: LogicalPosition<f64>,
    size: Size,
}

impl Place {
    fn of(monitor: &MonitorHandle) -> Place {
        let scale = monitor.scale_factor();
        let size: LogicalSize<u32> = monitor.size().to_logical(scale);
        Place { at: monitor.position().to_logical(scale), size: (size.width, size.height) }
    }

    /// Where a window of `size` is in the middle of it, or at its corner with no room to be.
    fn middle(&self, size: Size) -> LogicalPosition<f64> {
        let before = |screen: u32, window: u32| f64::from(screen.saturating_sub(window)) / 2.0;
        LogicalPosition::new(self.at.x + before(self.size.0, size.0), self.at.y + before(self.size.1, size.1))
    }
}

/// `attributes` with the program's icon, where the system gives a window one. A Mac has none but
/// the program's own, which its package brings.
#[cfg(not(any(windows, target_os = "linux")))]
fn with_icon(attributes: WindowAttributes) -> WindowAttributes {
    attributes
}

/// In the window's corner, and in the taskbar.
#[cfg(windows)]
fn with_icon(attributes: WindowAttributes) -> WindowAttributes {
    use winit::platform::windows::WindowAttributesExtWindows;
    attributes.with_window_icon(icon(32)).with_taskbar_icon(icon(256))
}

/// X11 takes the picture. Wayland takes a name and looks for `openparkan.desktop`, which has it.
#[cfg(target_os = "linux")]
fn with_icon(attributes: WindowAttributes) -> WindowAttributes {
    use winit::platform::wayland::WindowAttributesExtWayland;
    attributes.with_name("openparkan", "openparkan").with_window_icon(icon(128))
}

#[cfg(any(windows, target_os = "linux"))]
fn icon(side: u32) -> Option<winit::window::Icon> {
    winit::window::Icon::from_rgba(icon_pixels(side)?, side, side).ok()
}

/// `packaging/icon.png` at `side` pixels a side, which divides the picture's own: each the mean
/// of those it stands for, weighed by how solid they are.
#[cfg(any(windows, target_os = "linux", test))]
fn icon_pixels(side: u32) -> Option<Vec<u8>> {
    const ICON: &[u8] = include_bytes!("../../../../packaging/icon.png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(ICON)).read_info().ok()?;
    let mut whole = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut whole).ok()?;
    if frame.color_type != png::ColorType::Rgba || frame.width != frame.height {
        return None;
    }
    let (wide, side, step) = (frame.width as usize, side as usize, (frame.width / side) as usize);
    let mut out = Vec::with_capacity(side * side * 4);
    for (row, column) in (0..side).flat_map(|r| (0..side).map(move |c| (r, c))) {
        let mut sum = [0u32; 4];
        for (y, x) in (0..step).flat_map(|y| (0..step).map(move |x| (y, x))) {
            let at = ((row * step + y) * wide + column * step + x) * 4;
            let alpha = u32::from(whole[at + 3]);
            (0..3).for_each(|c| sum[c] += u32::from(whole[at + c]) * alpha);
            sum[3] += alpha;
        }
        let solid = sum[3].max(1);
        out.extend([sum[0] / solid, sum[1] / solid, sum[2] / solid].map(|c| c as u8));
        out.push((sum[3] / (step * step) as u32) as u8);
    }
    Some(out)
}

/// What the program makes of an event of its window before the menus or a mission hear it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// Fullscreen is asked for, or the window back.
    Switch,
    /// Nobody else's: part of what asked for it, or of where the system's cursor stands while
    /// the window's own points.
    Taken,
}

/// An open window, or where one would be for what is drawn without.
pub struct Desk {
    window: Option<Arc<Window>>,
    pub mouse: Mouse,
    keys: SwitchKeys,
    /// Its size when last it was a window.
    size: Size,
    /// Whether it was fullscreen, and its size as a window, as they opened or were last kept.
    kept: (bool, Size),
    /// The next time it is a window it is given that size: it opened fullscreen, or has been
    /// asked to have it.
    settling: bool,
    attended: bool,
    /// The window has the keyboard.
    focused: bool,
    /// Cmd was pressed, for a shortcut of the system's that may want the mouse, and nothing has
    /// been clicked since.
    let_go: bool,
    /// Nothing of it is to be seen, as the system tells it.
    covered: bool,
    /// When the last frame began.
    frame: Instant,
}

impl Desk {
    /// No window, and a picture of `size`.
    pub fn none(size: Size) -> Desk {
        Desk {
            window: None,
            mouse: Mouse::new(OfWindow::none()),
            keys: SwitchKeys { mac: cfg!(target_os = "macos"), ..Default::default() },
            size,
            kept: (false, size),
            settling: false,
            attended: false,
            focused: false,
            let_go: false,
            covered: false,
            frame: Instant::now(),
        }
    }

    /// [`Self::none`], with somebody at it who can leave it for another window.
    #[cfg(test)]
    pub fn attend(&mut self) {
        (self.attended, self.focused) = (true, true);
    }

    /// An event of the window; `None` for what is left to the menus or the mission.
    pub fn hear(&mut self, event: &WindowEvent) -> Option<Heard> {
        match event {
            WindowEvent::Resized(size) if size.width > 0 => {
                self.mouse.resized();
                // Stretched over the screen, fullscreen or not, it keeps the size it has in
                // between.
                if let Some(window) = self.window.as_ref()
                    && !(self.settling || self.fullscreen() || window.is_maximized())
                {
                    let size: LogicalSize<u32> = size.to_logical(window.scale_factor());
                    self.size = (size.width, size.height);
                }
                None
            }
            WindowEvent::Occluded(covered) => {
                self.covered = *covered;
                None
            }
            WindowEvent::RedrawRequested => {
                self.frame = Instant::now();
                None
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.keys.held = modifiers.state();
                None
            }
            WindowEvent::Focused(focused) => {
                (self.focused, self.let_go, self.keys.taken) = (*focused, false, None);
                if !focused {
                    self.mouse.hold(Hold::Free);
                }
                None
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else { return None };
                let pressed = event.state == ElementState::Pressed;
                // Whatever the system has said of it, the keyboard is this window's.
                self.focused |= pressed;
                if pressed && matches!(code, KeyCode::SuperLeft | KeyCode::SuperRight) {
                    self.let_go = true;
                    self.mouse.hold(Hold::Free);
                }
                self.keys.key(code, pressed, event.repeat)
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, .. } => {
                self.let_go = false;
                None
            }
            _ => self.mouse.hear(event).then_some(Heard::Taken),
        }
    }

    /// Whether the player has left it for another window.
    pub fn left(&self) -> bool {
        self.attended && !self.focused
    }

    /// Whether somebody is at it, and not the command line alone.
    pub fn attended(&self) -> bool {
        self.attended
    }

    /// Whether there is anything of it to draw: not put away, nor behind another.
    pub fn seen(&self) -> bool {
        self.window.as_ref().is_some_and(|window| {
            let size = window.inner_size();
            !self.covered && size.width > 0 && size.height > 0 && window.is_minimized() != Some(true)
        })
    }

    /// When the next frame is due, or at once: the screen holds back the frames it shows.
    pub fn due(&self) -> Option<Instant> {
        let rest = rest(self.left(), self.seen())?;
        Some(self.frame + rest)
    }

    /// What there is to see to before the next event.
    pub fn settle(&mut self) {
        // A Mac gives a window that opened fullscreen the whole screen to come back to, and one
        // asked for a size while it is fullscreen has none.
        if self.settling && !self.fullscreen() {
            self.settling = false;
            self.resize(self.size);
        }
    }

    pub fn fullscreen(&self) -> bool {
        self.window.as_ref().is_some_and(|w| w.fullscreen().is_some())
    }

    /// Into fullscreen, or back out of it, whichever way the window came to be as it is: a Mac's
    /// has a button of its own. Returns whether it is fullscreen from now on.
    pub fn switch(&mut self) -> bool {
        let on = !self.fullscreen();
        if let Some(window) = &self.window {
            window.set_fullscreen(on.then_some(BORDERLESS));
        }
        (self.kept.0, self.let_go) = (on, false);
        on
    }

    /// Out of the way of a dialog of the system's, for as long as `show` has one up: a fullscreen
    /// window could lie over it, and a mouse that is held could not answer it.
    pub fn aside(&mut self, show: impl FnOnce()) {
        self.mouse.hold(Hold::Free);
        let window = self.window.as_ref().filter(|w| w.fullscreen().is_some());
        if let Some(window) = window {
            window.set_fullscreen(None);
        }
        show();
        if let Some(window) = window {
            window.set_fullscreen(Some(BORDERLESS));
        }
    }

    /// Whether the mouse is the window's for as long as it has the keyboard, as it is in
    /// fullscreen: there is nothing of the system's there to point at, and at an edge the cursor
    /// turns the command view's camera, which it must not slide past to another monitor.
    pub fn keeps_mouse(&self) -> bool {
        self.attended && self.focused && !self.let_go && self.fullscreen()
    }

    /// Its size when it is not fullscreen.
    pub fn size(&self) -> Size {
        self.size
    }

    /// The sizes its monitor has room for.
    pub fn sizes(&self) -> Vec<Size> {
        let (width, height) = match self.window.as_ref().and_then(|w| w.current_monitor()) {
            Some(monitor) => Place::of(&monitor).size,
            None => return SIZES.to_vec(),
        };
        SIZES.into_iter().filter(|&(w, h)| w <= width && h <= height).collect()
    }

    /// Fullscreen or a window of `size`, or fullscreen and that once it is a window.
    pub fn be(&mut self, fullscreen: bool, size: Size) {
        if size != self.size {
            (self.size, self.settling) = (size, true);
        }
        if fullscreen != self.fullscreen() {
            self.switch();
        }
    }

    /// A window of `size`, in the middle of the monitor it is on.
    fn resize(&mut self, size: Size) {
        let Some(window) = &self.window else { return };
        let _ = window.request_inner_size(logical(size));
        if let Some(monitor) = window.current_monitor() {
            window.set_outer_position(Place::of(&monitor).middle(size));
        }
    }

    /// Whether the window is fullscreen and its size as one that is not, each if it has changed.
    pub fn changed(&self) -> (Option<bool>, Option<Size>) {
        let (fullscreen, size) = (self.fullscreen(), self.size);
        ((fullscreen != self.kept.0).then_some(fullscreen), (size != self.kept.1).then_some(size))
    }
}

/// How long after a frame the next one is.
fn rest(left: bool, seen: bool) -> Option<Duration> {
    match (left, seen) {
        (true, _) => Some(IDLE),
        (false, false) => Some(UNSEEN),
        (false, true) => None,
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

    #[test]
    fn a_window_opens_as_it_was_left_or_at_the_largest_size_that_leaves_the_screen_some_room() {
        let area = |(w, h): Size| w * h;
        assert!(SIZES.windows(2).all(|two| area(two[0]) < area(two[1])), "each larger than the last");
        let first = |screen| opens_at(Some(screen), None);
        assert_eq!(first((2560, 1440)), (1920, 1080));
        assert_eq!(first((1920, 1080)), (1366, 768));
        assert_eq!(first((1512, 982)), (1024, 768), "a laptop of 3024 x 1964 pixels, two to a unit");
        assert_eq!(first((1080, 1920)), (800, 600), "a monitor on its side");
        assert_eq!(first((640, 400)), LEAST, "no room for any");
        assert_eq!(opens_at(None, None), (1280, 720), "a system that names no monitor");
        // As it was left, to the screen's own edges but no further, and never under the least.
        assert_eq!(opens_at(Some((2560, 1440)), Some((2560, 1300))), (2560, 1300));
        assert_eq!(opens_at(Some((1512, 982)), Some((1920, 1080))), (1024, 768), "from a larger monitor");
        assert_eq!(opens_at(Some((2560, 1440)), Some((20, 20))), LEAST);
    }

    #[test]
    fn a_window_is_put_in_the_middle_of_its_own_monitor() {
        let place = Place { at: LogicalPosition::new(2560.0, -200.0), size: (1080, 1920) };
        assert_eq!(place.middle((800, 600)), LogicalPosition::new(2700.0, 460.0));
        assert_eq!(place.middle((1920, 1080)), LogicalPosition::new(2560.0, 220.0), "its corner is in sight");
    }

    /// Frames come as fast as they are drawn only where a screen shows them.
    #[test]
    fn a_window_left_or_unseen_waits_between_its_frames() {
        assert_eq!(rest(false, true), None);
        for (left, seen) in [(true, true), (true, false), (false, false)] {
            assert!(rest(left, seen).is_some_and(|rest| rest >= UNSEEN), "{left} {seen}");
        }
        // Its mission, worked by the command line, keeps the ticks it would have.
        assert!(UNSEEN.as_secs_f64() * 1000.0 <= crate::TICK_MS);
    }

    #[test]
    fn the_icon_is_the_packages_at_every_size_a_system_asks_for() {
        for side in [32, 128, 256] {
            let pixels = icon_pixels(side).expect("packaging/icon.png");
            assert_eq!(pixels.len(), (side * side * 4) as usize);
            let at = |x: u32, y: u32| pixels[((y * side + x) * 4 + 3) as usize];
            assert_eq!((at(0, 0), at(side / 2, side / 2)), (0, 255), "round about, and solid inside");
        }
    }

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
