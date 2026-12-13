//! What went wrong and leaves the game to be played on, said in the menus, where a player reads it
//! with the window in front of them: the game has no words for it, and no dialog is worth it.

use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use anyhow::Error;
use parkan_formats::{fault, gamedir, log, userdir};
use parkan_world::save::Refused;

/// What is to be said, until a mission is started.
static NOTICES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// What a player can do about a file of the game's.
const REPAIR: &str = "Steam and GOG Galaxy can check the game's files and put them right.";

fn notices() -> MutexGuard<'static, Vec<String>> {
    NOTICES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Have the menus say `text`, once however often it is asked for.
pub fn post(text: String) {
    let mut notices = notices();
    if !notices.contains(&text) {
        notices.push(text);
    }
}

/// It has been read: a mission is being started.
pub fn clear() {
    notices().clear();
}

/// All there is to say, or nothing.
pub fn posted() -> Option<String> {
    let notices = notices();
    (!notices.is_empty()).then(|| notices.join("\n"))
}

/// The mission at `mission` would not load, or not go on.
pub fn no_mission(mission: &str, e: &Error) {
    fault!("cannot start {mission}: {e:#}");
    post(format!("The mission cannot be started: {e:#}. {REPAIR}"));
}

/// The save in slot number `slot` would not load; what there is to say of it.
pub fn not_loaded(slot: usize, e: &Error) -> String {
    fault!("cannot load the save in slot {slot}: {e:#}");
    match e.downcast_ref::<Refused>() {
        Some(why) => why.to_string(),
        None => format!("The saved game cannot be loaded: {}", sentence(&format!("{e:#}"))),
    }
}

/// [`not_loaded`], in the menus.
pub fn no_save(slot: usize, e: &Error) {
    post(not_loaded(slot, e));
}

/// Something of the player's, `what`, could not be written into their folder.
pub fn not_kept(what: &str, e: &Error) {
    fault!("cannot keep {what}: {e:#}");
    cannot_write(&format!("{e:#}"));
}

/// A game the player saved was not written; why, as the mission being played has room to say it.
pub fn not_saved(e: &Error) -> String {
    fault!("cannot save the game: {e:#}");
    post(format!(
        "A game you saved was not kept, and what was in its slot before is still there: {}",
        sentence(&log::without_home(&format!("{e:#}")))
    ));
    sentence(&e.root_cause().to_string())
}

/// The player's folder takes no files, so that everything is forgotten in the end.
pub fn cannot_write(why: &str) {
    let folder = userdir::find().map_or_else(|| "your own folder".to_owned(), |f| f.display().to_string());
    post(format!(
        "Nothing can be written to {}, so your settings and the missions you win are forgotten when you \
         close the game. ({})",
        log::without_home(&folder),
        log::without_home(why)
    ));
}

/// The computer has nothing to play a sound through, or will not let it be had.
pub fn no_sound_device(why: &str) {
    fault!("no sound: {why}");
    post(format!("There is no sound: {} It is tried again when a mission starts.", sentence(why)));
}

/// The game's sounds could not be had.
pub fn no_sounds(why: &str) {
    fault!("no sound: {why}");
    post(format!("There is no sound: {} {REPAIR}", sentence(why)));
}

/// Look whether the game at `game` is whole, and say so if it is not.
pub fn look_over(game: &Path) {
    let wrong = gamedir::damage(game);
    if !wrong.is_empty() {
        let wrong = wrong.join(", ");
        fault!("the game is not whole: {wrong}");
        post(format!("The game is not whole: {wrong}. {REPAIR}"));
    }
}

/// The game at `game` could not be opened for what is in it.
pub fn damaged(game: &Path) -> String {
    format!(
        "The game's files could not be read. One may be missing or damaged in {}. {REPAIR}",
        game.display()
    )
}

fn sentence(text: &str) -> String {
    let text = text.trim();
    if text.ends_with('.') { text.to_owned() } else { format!("{text}.") }
}
