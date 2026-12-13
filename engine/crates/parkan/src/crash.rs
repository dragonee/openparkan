//! What a panic leaves behind: its message, its place and the way to it in the log, and a dialog
//! that says so to a player, who has no terminal to read.
//!
//! The panic's own hook writes the log and no more. The dialog is the main thread's to open, once
//! it has come back out of the panic with the window gone, or the next time round its loop when it
//! was another thread that went down: macOS takes a dialog from no other thread, and a full screen
//! with the mouse held in it would be over one. Only a panic on the way out of another, after
//! which Rust stops the program where it stands, has the hook itself see to the dialog.

use std::backtrace::Backtrace;
use std::cell::{Cell, RefCell};
use std::io::IsTerminal;
use std::panic::{AssertUnwindSafe, PanicHookInfo, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};
use parkan_formats::log;
use rfd::MessageLevel;
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use crate::dialog;

/// Where a report goes.
const REPORTS: &str = "https://github.com/dragonee/openparkan/issues";

/// A release on Windows has no console, whatever it was started from.
const NO_CONSOLE: bool = cfg!(all(windows, not(debug_assertions)));

/// Whether somebody is there to be shown a dialog. Until the command line is read nobody is known
/// to be, but where no terminal can be what it was typed in.
static PLAYER: AtomicBool = AtomicBool::new(NO_CONSOLE);
/// The main thread has panicked: the program is over.
static OVER: AtomicBool = AtomicBool::new(false);
static TELLING: Mutex<Telling> = Mutex::new(Telling::Nothing);

/// How far the player has been told of a panic. Only the first is told: what comes after it comes
/// of it.
enum Telling {
    Nothing,
    Due(String),
    /// The dialog is up.
    Now,
    Done,
}

fn telling() -> MutexGuard<'static, Telling> {
    TELLING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether a dialog may be opened.
pub fn player() -> bool {
    PLAYER.load(Ordering::Relaxed)
}

/// Whether the main thread has panicked.
pub fn over() -> bool {
    OVER.load(Ordering::Relaxed)
}

/// Have panics logged from now on, and told in a dialog unless `hands_off` or a terminal shows
/// them. The main thread's to call.
pub fn watch(hands_off: bool) {
    PLAYER.store(!hands_off && (NO_CONSOLE || !std::io::stderr().is_terminal()), Ordering::Relaxed);
    let main = std::thread::current().id();
    let as_ever = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        panicked(info, main);
        as_ever(info);
        if AGAIN.try_with(Cell::get).unwrap_or(true) {
            last_chance(main);
        }
    }));
}

/// Run what may meet a file it can make nothing of. A panic in it is logged as any other is, and
/// comes back as an error, with the program going on.
pub fn contained<T>(run: impl FnOnce() -> Result<T>) -> Result<T> {
    CONTAINED.set(Some(String::new()));
    let done = catch_unwind(AssertUnwindSafe(run));
    let said = CONTAINED.take();
    done.unwrap_or_else(|_| {
        ONCE.set(false);
        Err(anyhow!("{}", said.unwrap_or_default()))
    })
}

thread_local! {
    /// What the panic said that is to come back as an error, once there has been one.
    static CONTAINED: RefCell<Option<String>> = const { RefCell::new(None) };
    /// This thread has panicked, and has panicked since.
    static ONCE: Cell<bool> = const { Cell::new(false) };
    static AGAIN: Cell<bool> = const { Cell::new(false) };
}

/// Nothing in here may panic: that ends the program at once, with nothing said.
fn panicked(info: &PanicHookInfo, main: ThreadId) {
    let again = ONCE.try_with(|once| once.replace(true)).unwrap_or(true);
    if again {
        let _ = AGAIN.try_with(|again| again.set(true));
    }
    let thread = std::thread::current();
    let name = match thread.name() {
        _ if thread.id() == main => "the main thread".to_owned(),
        Some(name) => format!("the thread {name}"),
        None => "a thread of no name".to_owned(),
    };
    let message = info.payload_as_str().unwrap_or("a panic with no words").trim();
    let place = info.location().map_or(String::new(), |at| format!(" ({}:{})", at.file(), at.line()));
    log::last_words(&format!("panic on {name}{place}: {message}\n{}", Backtrace::force_capture()));
    // The first lines are what went wrong; a graphics error goes on for a screenful.
    let message = message.lines().take(6).collect::<Vec<_>>().join("\n");
    let what = format!("{}{place}", message.chars().take(500).collect::<String>());
    let comes_back = CONTAINED.try_with(|contained| match contained.try_borrow_mut() {
        Ok(mut said) if said.is_some() && !again => {
            *said = Some(what.clone());
            true
        }
        _ => false,
    });
    if comes_back == Ok(true) {
        return;
    }
    if thread.id() == main {
        OVER.store(true, Ordering::Relaxed);
    }
    let mut telling = telling();
    if matches!(*telling, Telling::Nothing) || thread.id() == main && matches!(*telling, Telling::Done) {
        *telling = Telling::Due(what);
    }
}

/// A second panic on one thread, while the first was still on its way out, stops the program as
/// soon as the hook returns: the player is told now, or with the main thread told first if it is
/// another's and it is there to do it.
fn last_chance(main: ThreadId) {
    if std::thread::current().id() == main {
        return tell();
    }
    let since = Instant::now();
    loop {
        match *telling() {
            Telling::Nothing | Telling::Done => return,
            Telling::Due(_) if since.elapsed() > Duration::from_secs(5) => return,
            Telling::Due(_) | Telling::Now => {}
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Whether a panic waits to be told of.
pub fn due() -> bool {
    matches!(*telling(), Telling::Due(_))
}

/// Tell the player of a panic they have not been told of, if there is one. The main thread's to
/// call.
pub fn tell() {
    let what = {
        let mut telling = telling();
        let Telling::Due(what) = &mut *telling else { return };
        let what = std::mem::take(what);
        *telling = Telling::Now;
        what
    };
    if player() {
        let (title, text) = words(&what, over());
        match log::path().filter(|path| path.is_file()) {
            Some(path) => dialog::say_with_log(MessageLevel::Error, title, &text, &path),
            None => dialog::say(MessageLevel::Error, title, &text),
        }
    }
    *telling() = Telling::Done;
}

/// What a player reads: a title, and the rest of it.
fn words(what: &str, over: bool) -> (&'static str, String) {
    let (title, then) = if over {
        ("openparkan has crashed", "It is a fault of openparkan's and nothing you did.")
    } else {
        (
            "A part of openparkan has stopped",
            "The game goes on, but something may be missing from it until you start it again, the sound perhaps.",
        )
    };
    (title, format!("{what}\n\n{then} Please report it, with the log and what you were doing, at {REPORTS}"))
}

/// `--panic WHERE`, for trying all this: on the main thread as the program starts (`start`) or as
/// it draws (`frame`), or on a thread of its own (`thread`); the last two with `-callback` inside a
/// call from C, which no panic comes out of, as the system's own calls are on macOS.
pub fn on_purpose(asked: &mut Option<String>, at_start: bool) {
    let Some(here) = asked.take_if(|here| (here == "start") == at_start) else { return };
    let thread = here.starts_with("thread");
    let panics = move || {
        if here.ends_with("-callback") {
            called_from_c();
        }
        panic!("asked for with --panic {here}");
    };
    if thread {
        let _ = std::thread::Builder::new().name("panics on purpose".to_owned()).spawn(panics);
    } else {
        panics();
    }
}

extern "C" fn called_from_c() {
    panic!("asked for in a call from C");
}

/// An event loop's program, which a panic in any of its events ends as if it had asked to be
/// closed. On macOS the system calls many of them, and a panic that reached it would stop the
/// program where it stands, its window still up.
pub struct Guarded<'a, T>(pub &'a mut T);

impl<T> Guarded<'_, T> {
    fn guard(&mut self, event_loop: &ActiveEventLoop, run: impl FnOnce(&mut T)) {
        if over() {
            return event_loop.exit();
        }
        if catch_unwind(AssertUnwindSafe(|| run(self.0))).is_err() {
            event_loop.exit();
        }
    }
}

impl<T: ApplicationHandler> ApplicationHandler for Guarded<'_, T> {
    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        self.guard(event_loop, |program| program.new_events(event_loop, cause));
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.guard(event_loop, |program| program.resumed(event_loop));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        self.guard(event_loop, |program| program.window_event(event_loop, id, event));
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, id: DeviceId, event: DeviceEvent) {
        self.guard(event_loop, |program| program.device_event(event_loop, id, event));
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.guard(event_loop, |program| program.about_to_wait(event_loop));
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        self.guard(event_loop, |program| program.suspended(event_loop));
    }

    /// After a panic as well: the window goes in it.
    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        let _ = catch_unwind(AssertUnwindSafe(|| self.0.exiting(event_loop)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_contained_panic_is_an_error_and_the_program_is_not_over() {
        watch(true);
        let damaged: Vec<u8> = Vec::new();
        let e = contained(|| Ok(damaged[7])).unwrap_err().to_string();
        assert!(e.contains("index is 7") && e.contains("crash.rs:"), "{e}");
        assert!(!over() && !due());
        // It leaves nothing behind for the next.
        assert_eq!(contained(|| Ok(1)).unwrap(), 1);
        assert_eq!(
            contained::<()>(|| Err(anyhow!("a file is missing"))).unwrap_err().to_string(),
            "a file is missing"
        );
        assert!(contained::<()>(|| panic!("again")).unwrap_err().to_string().starts_with("again"));
    }
}
