//! The system's own dialogs, for what is to be said where the game has no window to say it in.

use std::path::Path;
use std::process::Command;

use anyhow::Error;
use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

const TITLE: &str = "openparkan";

/// Tell the player what closed the program, which without a terminal nothing else does.
pub fn report(e: &Error) {
    say(MessageLevel::Error, "openparkan cannot go on", &format!("{e:#}"));
}

pub fn say(level: MessageLevel, title: &str, text: &str) {
    show(level, MessageButtons::Ok, title, text);
}

/// Say it, and ask whether to open the folder the file at `log` is in, with the file picked out.
pub fn say_with_log(level: MessageLevel, title: &str, text: &str, log: &Path) {
    let text = format!("{text}\n\nShow the log file now?");
    if show(level, MessageButtons::YesNo, title, &text) {
        let _ = show_file(log).spawn();
    }
}

/// Whether the player said yes.
fn show(level: MessageLevel, buttons: MessageButtons, title: &str, text: &str) -> bool {
    let title = if cfg!(target_os = "macos") { title.to_owned() } else { format!("{TITLE}: {title}") };
    // On Linux the library asks through zenity alone, which KDE comes without.
    if cfg!(all(unix, not(target_os = "macos"))) && !in_path("zenity") && in_path("kdialog") {
        let kind = match (&buttons, level) {
            (MessageButtons::YesNo, _) => "--yesno",
            (_, MessageLevel::Info) => "--msgbox",
            (_, MessageLevel::Warning) => "--sorry",
            (_, MessageLevel::Error) => "--error",
        };
        let asked = Command::new("kdialog").args(["--title", &title, kind, text]).status();
        return asked.is_ok_and(|status| status.success());
    }
    let dialog = MessageDialog::new().set_level(level).set_title(title).set_description(text);
    dialog.set_buttons(buttons).show() == MessageDialogResult::Yes
}

fn in_path(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|dir| dir.join(program).is_file()))
}

/// What opens the folder a file is in, where the system's own file manager is asked by a command.
fn show_file(file: &Path) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut command = Command::new("explorer");
        // Its own way with quotes: they go round the path and not round the whole.
        command.raw_arg(format!("/select,\"{}\"", file.display()));
        command
    }
    #[cfg(target_os = "macos")]
    {
        let mut command = Command::new("open");
        command.arg("-R").arg(file);
        command
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let mut command = Command::new("xdg-open");
        command.arg(file.parent().unwrap_or(file));
        command
    }
}
