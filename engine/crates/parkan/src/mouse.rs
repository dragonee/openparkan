//! The mouse, as the window has it: the system's to come and go, held still for the hero to look
//! by, or pointing and kept in the window.

use std::sync::Arc;

use winit::dpi::PhysicalPosition;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Cursor, CursorGrabMode, CursorIcon, CustomCursor, Window};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hold {
    /// The system's cursor comes and goes.
    #[default]
    Free,
    /// It stands still, and the hero turns by what the mouse moves.
    Look,
    /// It points, and cannot leave the window: not for a second monitor, nor for a menu bar the
    /// system would slide in at the top of the screen.
    Point,
}

/// What the system can do with its cursor for a window.
pub trait System {
    /// Whether it could.
    fn grab(&self, mode: CursorGrabMode) -> bool;
    /// Move the cursor to a pixel of the window.
    fn put(&self, at: [f64; 2]);
    /// Draw the cursor or do not; `blank` is a drawn one with nothing in it.
    fn draw(&self, drawn: bool, blank: bool);
    /// The window's size in pixels, and how many of them are to one of the mouse's own steps.
    fn size(&self) -> ([f64; 2], f64);
}

/// The window, if there is one, and a cursor with nothing in it.
pub struct OfWindow {
    window: Option<Arc<Window>>,
    blank: Option<CustomCursor>,
}

impl OfWindow {
    pub fn new(window: Arc<Window>, event_loop: &ActiveEventLoop) -> OfWindow {
        let blank = CustomCursor::from_rgba(vec![0; 32 * 32 * 4], 32, 32, 0, 0).ok();
        OfWindow { window: Some(window), blank: blank.map(|b| event_loop.create_custom_cursor(b)) }
    }

    pub fn none() -> OfWindow {
        OfWindow { window: None, blank: None }
    }
}

impl System for OfWindow {
    fn grab(&self, mode: CursorGrabMode) -> bool {
        self.window.as_ref().is_some_and(|w| w.set_cursor_grab(mode).is_ok())
    }

    fn put(&self, [x, y]: [f64; 2]) {
        if let Some(window) = &self.window {
            let _ = window.set_cursor_position(PhysicalPosition::new(x, y));
        }
    }

    fn draw(&self, drawn: bool, blank: bool) {
        let Some(window) = &self.window else { return };
        window.set_cursor(match &self.blank {
            Some(nothing) if blank => Cursor::Custom(nothing.clone()),
            _ => Cursor::Icon(CursorIcon::Default),
        });
        window.set_cursor_visible(drawn);
    }

    fn size(&self) -> ([f64; 2], f64) {
        let Some(window) = &self.window else { return ([0.0; 2], 1.0) };
        let size = window.inner_size();
        ([f64::from(size.width), f64::from(size.height)], window.scale_factor())
    }
}

pub struct Mouse<S: System = OfWindow> {
    system: S,
    /// On Windows a hidden cursor that is kept in the window is kept on the one pixel in its
    /// middle (winit's `refresh_os_cursor`), so there one that points is drawn with nothing in it.
    windows: bool,
    hold: Hold,
    /// The system draws its cursor over the window; hidden, the menus and the cockpit draw theirs.
    shown: bool,
    /// Where the cursor was last, while it is over the window.
    at: Option<[f64; 2]>,
    /// A cursor of the window's own, which the mouse moves while the system's stands still: on a
    /// Mac, where that is all a window may ask.
    own: Option<[f64; 2]>,
    /// The window's own cursor has moved since [`Mouse::news`].
    moved: bool,
    /// The system's was put somewhere, and the next movement has that jump in it.
    jumped: bool,
}

impl<S: System> Mouse<S> {
    pub fn new(system: S) -> Mouse<S> {
        let windows = cfg!(windows);
        let (at, own) = (None, None);
        Mouse { system, windows, hold: Hold::Free, shown: true, at, own, moved: false, jumped: false }
    }

    /// Hold the mouse so, if it is not already; whether it is.
    pub fn hold(&mut self, hold: Hold) -> bool {
        if hold == self.hold {
            return true;
        }
        self.let_go();
        let held = match hold {
            Hold::Free => true,
            Hold::Look => self.stand() || self.system.grab(CursorGrabMode::Confined),
            Hold::Point => {
                self.draw(Hold::Point);
                self.system.grab(CursorGrabMode::Confined) || {
                    self.own = if self.stand() { self.at } else { None };
                    self.moved = self.own.is_some();
                    self.own.is_some()
                }
            }
        };
        self.hold = if held { hold } else { Hold::Free };
        self.draw(self.hold);
        held
    }

    /// Have the system's cursor stand still, in the window, as a click lands where it stands;
    /// whether it can.
    fn stand(&mut self) -> bool {
        let stands = self.system.grab(CursorGrabMode::Locked);
        if !stands || self.at.is_some() {
            return stands;
        }
        self.system.grab(CursorGrabMode::None);
        let ([width, height], _) = self.system.size();
        self.put([(width / 2.0).floor(), (height / 2.0).floor()]);
        self.system.grab(CursorGrabMode::Locked)
    }

    /// The cursor goes on from where the window's own was.
    fn let_go(&mut self) {
        if self.hold == Hold::Free {
            return;
        }
        self.system.grab(CursorGrabMode::None);
        self.hold = Hold::Free;
        if let Some(own) = self.own.take() {
            self.put(own);
        }
    }

    fn put(&mut self, at: [f64; 2]) {
        self.system.put(at);
        self.at = Some(at);
        self.jumped = true;
    }

    /// The system's cursor is drawn over the window, or it is not.
    pub fn show(&mut self, shown: bool) {
        if shown != self.shown {
            self.shown = shown;
            self.draw(self.hold);
        }
    }

    fn draw(&self, hold: Hold) {
        let blank = self.windows && hold == Hold::Point && !self.shown;
        self.system.draw(self.shown || blank, blank);
    }

    /// The window has another size, and perhaps another place: what is held is held in that.
    pub fn resized(&mut self) {
        let ([width, height], _) = self.system.size();
        let within = |&[x, y]: &[f64; 2]| x < width && y < height;
        // Only the window's own cursor went along.
        self.own = self.own.filter(within);
        let hold = self.hold;
        if self.own.is_none() {
            self.at = None;
        }
        self.let_go();
        self.hold(hold);
    }

    /// An event of the window; whether it is the system's cursor's alone, which is not the one
    /// that points.
    pub fn hear(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::CursorMoved { .. }
            | WindowEvent::CursorEntered { .. }
            | WindowEvent::CursorLeft { .. }
                if self.own.is_some() =>
            {
                return true;
            }
            WindowEvent::CursorMoved { position, .. } => self.at = Some([position.x, position.y]),
            WindowEvent::CursorLeft { .. } if self.hold == Hold::Free => self.at = None,
            _ => {}
        }
        false
    }

    /// The mouse moved by so much; whether anybody should be told.
    pub fn moved(&mut self, (dx, dy): (f64, f64)) -> bool {
        if std::mem::take(&mut self.jumped) {
            return false;
        }
        let ([width, height], scale) = self.system.size();
        if let Some([x, y]) = self.own.as_mut() {
            *x = (*x + dx * scale).clamp(0.0, (width - 1.0).max(0.0));
            *y = (*y + dy * scale).clamp(0.0, (height - 1.0).max(0.0));
            self.moved = true;
        }
        true
    }

    /// Where the window's own cursor has come to, once for each time it moves.
    pub fn news(&mut self) -> Option<PhysicalPosition<f64>> {
        self.own.filter(|_| std::mem::take(&mut self.moved)).map(|[x, y]| PhysicalPosition::new(x, y))
    }
}

/// The mouse is let go with the window, however that goes: what a Mac's cursor is held to outlives
/// it, and a dialog may come after.
impl<S: System> Drop for Mouse<S> {
    fn drop(&mut self) {
        self.hold(Hold::Free);
        self.show(true);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// A system that can keep the cursor in, or stand it still, or both, and what it was asked.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Fake {
        confines: bool,
        locks: bool,
        size: [f64; 2],
        scale: f64,
        grab: CursorGrabMode,
        put: Option<[f64; 2]>,
        drawn: (bool, bool),
    }

    impl System for &RefCell<Fake> {
        fn grab(&self, mode: CursorGrabMode) -> bool {
            let mut fake = self.borrow_mut();
            let can = match mode {
                CursorGrabMode::None => true,
                CursorGrabMode::Confined => fake.confines,
                CursorGrabMode::Locked => fake.locks,
            };
            if can {
                fake.grab = mode;
            }
            can
        }

        fn put(&self, at: [f64; 2]) {
            // A Mac's cursor moves again once it has been put somewhere, and Windows puts it
            // nowhere outside what it is held to.
            assert_eq!(self.borrow().grab, CursorGrabMode::None, "let go before it is put");
            self.borrow_mut().put = Some(at);
        }

        fn draw(&self, drawn: bool, blank: bool) {
            self.borrow_mut().drawn = (drawn, blank);
        }

        fn size(&self) -> ([f64; 2], f64) {
            (self.borrow().size, self.borrow().scale)
        }
    }

    fn system(confines: bool, locks: bool) -> RefCell<Fake> {
        let (grab, size) = (CursorGrabMode::None, [1280.0, 960.0]);
        RefCell::new(Fake { confines, locks, size, scale: 2.0, grab, put: None, drawn: (true, false) })
    }

    fn mouse(system: &RefCell<Fake>, windows: bool) -> Mouse<&RefCell<Fake>> {
        let mut mouse = Mouse::new(system);
        mouse.windows = windows;
        mouse
    }

    fn over(x: f64, y: f64) -> WindowEvent {
        let (device_id, position) = (winit::event::DeviceId::dummy(), PhysicalPosition::new(x, y));
        WindowEvent::CursorMoved { device_id, position }
    }

    fn at(x: f64, y: f64) -> Option<PhysicalPosition<f64>> {
        Some(PhysicalPosition::new(x, y))
    }

    #[test]
    fn on_a_mac_the_windows_own_cursor_points_and_stops_at_its_edges() {
        let mac = system(false, true);
        let mut mouse = mouse(&mac, false);
        mouse.show(false);
        assert!(!mouse.hear(&over(100.0, 50.0)));
        assert!(mouse.hold(Hold::Point));
        assert_eq!(mac.borrow().grab, CursorGrabMode::Locked);
        assert_eq!((mac.borrow().put, mouse.news()), (None, at(100.0, 50.0)), "it goes on from where it was");
        // Two pixels to one of the mouse's steps, and no further than the last pixel.
        assert!(mouse.moved((10.0, 5.0)));
        assert_eq!((mouse.news(), mouse.news()), (at(120.0, 60.0), None), "told once");
        mouse.moved((5000.0, -5000.0));
        assert_eq!(mouse.news(), at(1279.0, 0.0), "no second monitor, and no menu bar");
        mouse.moved((-1.0, 0.0));
        assert_eq!(mouse.news(), at(1277.0, 0.0), "and back at once");
        // The system's, which stands still, says nothing of where this one is.
        assert!(mouse.hear(&over(100.0, 50.0)));
        assert!(mouse.hear(&WindowEvent::CursorLeft { device_id: winit::event::DeviceId::dummy() }));
        // Let go, the system's goes on from there.
        assert!(mouse.hold(Hold::Free));
        assert_eq!((mac.borrow().put, mac.borrow().grab), (Some([1277.0, 0.0]), CursorGrabMode::None));
    }

    #[test]
    fn a_cursor_outside_the_window_is_put_in_its_middle_and_that_jump_moves_nothing() {
        let mac = system(false, true);
        let mut mouse = mouse(&mac, false);
        for hold in [Hold::Look, Hold::Point] {
            mouse.hear(&WindowEvent::CursorLeft { device_id: winit::event::DeviceId::dummy() });
            assert!(mouse.hold(hold));
            assert_eq!((mac.borrow().put, mac.borrow().grab), (Some([640.0, 480.0]), CursorGrabMode::Locked));
            assert!(!mouse.moved((900.0, 0.0)), "the jump");
            assert!(mouse.moved((1.0, 0.0)), "the hand");
            mouse.hold(Hold::Free);
            mac.borrow_mut().put = None;
        }
    }

    #[test]
    fn what_is_held_is_held_in_the_window_the_switch_makes() {
        let mac = system(false, true);
        let mut mouse = mouse(&mac, false);
        mouse.hear(&over(1200.0, 900.0));
        mouse.hold(Hold::Look);
        mac.borrow_mut().size = [640.0, 480.0];
        mouse.resized();
        assert_eq!(mac.borrow().put, Some([320.0, 240.0]), "where it stood is another program's now");
        assert_eq!((mouse.hold, mac.borrow().grab), (Hold::Look, CursorGrabMode::Locked));
        mouse.hold(Hold::Point);
        mouse.news();
        mouse.moved((0.0, 0.0));
        mouse.moved((40.0, 0.0));
        mac.borrow_mut().size = [2560.0, 1440.0];
        mouse.resized();
        assert_eq!((mac.borrow().put, mouse.news()), (Some([400.0, 240.0]), at(400.0, 240.0)));
        assert_eq!((mouse.hold, mac.borrow().grab), (Hold::Point, CursorGrabMode::Locked));
    }

    /// Windows would keep a hidden one on the middle pixel, so it draws one with nothing in it.
    #[test]
    fn where_the_system_can_keep_its_cursor_in_the_window_it_does() {
        for (windows, locks) in [(true, true), (false, false)] {
            let system = system(true, locks);
            let mut mouse = mouse(&system, windows);
            mouse.show(false);
            assert_eq!(system.borrow().drawn, (false, false));
            assert!(mouse.hold(Hold::Point));
            assert_eq!(system.borrow().grab, CursorGrabMode::Confined);
            assert_eq!(system.borrow().drawn, (windows, windows));
            assert!(!mouse.hear(&over(3.0, 4.0)), "and its movements are the cursor's");
            assert_eq!(mouse.news(), None);
            assert!(mouse.hold(Hold::Look));
            assert_eq!(system.borrow().drawn, (false, false));
            let held = if locks { CursorGrabMode::Locked } else { CursorGrabMode::Confined };
            assert_eq!((system.borrow().grab, system.borrow().put), (held, None));
        }
    }

    #[test]
    fn the_mouse_is_let_go_with_the_window() {
        for hold in [Hold::Look, Hold::Point] {
            let mac = system(false, true);
            let mut mouse = mouse(&mac, false);
            mouse.show(false);
            mouse.hold(hold);
            drop(mouse);
            assert_eq!((mac.borrow().grab, mac.borrow().drawn), (CursorGrabMode::None, (true, false)));
        }
    }

    #[test]
    fn a_system_that_can_do_neither_leaves_the_cursor_alone() {
        let none = system(false, false);
        let mut mouse = mouse(&none, false);
        for hold in [Hold::Look, Hold::Point] {
            assert!(!mouse.hold(hold));
            assert_eq!((none.borrow().grab, none.borrow().put), (CursorGrabMode::None, None));
        }
    }
}
