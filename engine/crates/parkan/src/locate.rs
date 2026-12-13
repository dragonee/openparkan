//! Finding the game with the player's help: when no install is in the usual places the system's
//! own dialogs ask for its folder, and the menus open on what is chosen. They are the system's
//! because the engine has nothing of its own to write with: its font is in the install.

use std::path::PathBuf;

use anyhow::{Error, Result};
use parkan_formats::{fault, gamedir};
use rfd::{FileDialog, MessageDialog, MessageLevel};
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use crate::Args;
use crate::program::Program;

const TITLE: &str = "openparkan";
const PICK: &str = "Choose the folder of Parkan: Iron Strategy";

/// The program, once the player has said where the game is. The dialogs open from the event
/// loop: macOS puts a program's windows in front only once it has finished launching.
pub struct Locating {
    /// What to open the program with, until it has been asked for.
    args: Option<Args>,
    program: Option<Program>,
    failed: Option<Error>,
}

impl Locating {
    pub fn new(args: Args) -> Locating {
        Locating { args: Some(args), program: None, failed: None }
    }

    /// What closed the program, if it was not the player.
    pub fn outcome(self) -> Result<()> {
        match (self.failed, self.program) {
            (Some(e), _) => Err(e),
            (None, Some(program)) => program.outcome(),
            (None, None) => Ok(()),
        }
    }
}

impl ApplicationHandler for Locating {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(args) = self.args.take() {
            match ask().map(|game| Program::new(game, args)) {
                Some(Ok(program)) => self.program = Some(program),
                Some(Err(e)) => self.failed = Some(e),
                // The player's own choice, or a Linux with neither a desktop portal nor zenity
                // to ask through, which the dialogs do not tell apart.
                None => {
                    fault!("no folder was chosen for the game: --game DIR or PARKAN_DIR names one too")
                }
            }
        }
        match self.program.as_mut() {
            Some(program) => program.resumed(event_loop),
            None => event_loop.exit(),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if let Some(program) = self.program.as_mut() {
            program.window_event(event_loop, id, event);
        }
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, id: DeviceId, event: DeviceEvent) {
        if let Some(program) = self.program.as_mut() {
            program.device_event(event_loop, id, event);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(program) = self.program.as_mut() {
            program.about_to_wait(event_loop);
        }
    }
}

/// The install the player picks, kept for the next time; `None` once they give up.
fn ask() -> Option<PathBuf> {
    // Nothing hangs on the messages: a Linux without zenity shows none, and the folder dialog,
    // which is the desktop's own there, says what it wants in its title.
    say(
        MessageLevel::Info,
        "Where is Parkan: Iron Strategy?",
        "openparkan plays the game from your own copy of it, and none was found on this computer.\n\n\
         If you have it, choose its folder next: the one with iron_3d.exe in it. \
         If not, Steam and GOG both sell it.",
    );
    let mut title = PICK.to_owned();
    loop {
        let picked = FileDialog::new().set_title(&title).pick_folder()?;
        if let Some(game) = gamedir::install_at(&picked) {
            if let Err(e) = gamedir::choose(&game) {
                fault!("cannot keep the game's folder: {e}");
            }
            return Some(game);
        }
        say(
            MessageLevel::Warning,
            "The game is not in that folder",
            &format!(
                "{} has no Parkan: Iron Strategy in it.\n\n\
                 Choose the folder with iron_3d.exe, and the folders DATA and MISSIONS, in it. \
                 In Steam: right-click the game, Manage, Browse local files.",
                picked.display()
            ),
        );
        title = format!("The game is not in that folder. {PICK}");
    }
}

/// Tell the player what closed the program, which without a terminal nothing else does.
pub fn report(e: &Error) {
    say(MessageLevel::Error, "openparkan cannot go on", &format!("{e:#}"));
}

fn say(level: MessageLevel, title: &str, text: &str) {
    let title = if cfg!(target_os = "macos") { title.to_owned() } else { format!("{TITLE}: {title}") };
    MessageDialog::new().set_level(level).set_title(title).set_description(text).show();
}
