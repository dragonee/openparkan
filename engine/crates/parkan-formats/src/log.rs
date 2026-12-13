//! The log a player sends with a report: [`FILE`] in their own folder, begun afresh by each run
//! that opens it, with the run before's kept beside it.
//!
//! Nothing in it can stop the game: what cannot be written is gone without, and a log that is
//! full says so and ends. It is shown in public, so the player's home folder is written as `~`.
//!
//! [`note!`](crate::note) puts a line in it, and [`fault!`](crate::fault) says on the terminal
//! what went wrong and puts that in it too.

use std::fmt::Arguments;
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::{Duration, Instant};

/// The log, in the player's own folder, and the one of the run before.
pub const FILE: &str = "openparkan.log";
pub const PREVIOUS: &str = "openparkan.previous.log";

/// The most a log takes in, in bytes: a fault that comes back every frame in ever other words
/// would go on for ever.
const MOST: usize = 1 << 20;

/// The log that is open. Every line goes to the disk as it is written, so that one which ends
/// with the program, however that ends, has all that was said.
static LOG: Mutex<Option<Log>> = Mutex::new(None);

struct Log {
    file: File,
    started: Instant,
    private: Vec<(String, &'static str)>,
    written: usize,
    /// The line last written, and how often it has come again since.
    last: String,
    again: u64,
}

/// Say what went wrong on the terminal and in the log.
#[macro_export]
macro_rules! fault {
    ($($said:tt)*) => { $crate::log::fault(format_args!($($said)*)) };
}

/// Write a line in the log, and on no terminal.
#[macro_export]
macro_rules! note {
    ($($said:tt)*) => { $crate::log::note(format_args!($($said)*)) };
}

/// Begin the log in the player's own folder; where it is.
pub fn open() -> io::Result<PathBuf> {
    let path = path().ok_or_else(|| io::Error::other("the system names no folder to keep it in"))?;
    let log = Log::begin(&path, private())?;
    *lock() = Some(log);
    Ok(path)
}

/// Where the log is, whether or not it could be written.
pub fn path() -> Option<PathBuf> {
    crate::userdir::resolve(FILE)
}

/// [`note!`](crate::note).
pub fn note(said: Arguments) {
    if let Some(log) = lock().as_mut() {
        log.line(&said.to_string());
    }
}

/// [`fault!`](crate::fault).
pub fn fault(said: Arguments) {
    // `eprintln!` panics where the terminal is gone.
    let _ = writeln!(io::stderr(), "{said}");
    note(format_args!("fault: {said}"));
}

/// The last thing a program that is going down has to say. It goes in though the log is full, and
/// does without one that is not let go of: whoever has it may be who is going down.
pub fn last_words(said: &str) {
    for _ in 0..50 {
        let mut log = match LOG.try_lock() {
            Ok(log) => log,
            Err(TryLockError::Poisoned(log)) => log.into_inner(),
            Err(TryLockError::WouldBlock) => {
                std::thread::sleep(Duration::from_millis(10));
                continue;
            }
        };
        if let Some(log) = log.as_mut() {
            log.caught_up();
            log.put(said);
        }
        return;
    }
}

/// `said` with the player's home folder written as `~`, as the log writes it.
pub fn without_home(said: &str) -> String {
    without(said, &private())
}

fn lock() -> MutexGuard<'static, Option<Log>> {
    LOG.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Log {
    fn begin(path: &Path, private: Vec<(String, &'static str)>) -> io::Result<Log> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // There is none before the first run. One that will not move is written over.
        let _ = std::fs::rename(path, path.with_file_name(PREVIOUS));
        let file = File::create(path)?;
        Ok(Log { file, started: Instant::now(), private, written: 0, last: String::new(), again: 0 })
    }

    /// A line, or a count of it if it is the last one again.
    fn line(&mut self, said: &str) {
        if said == self.last {
            self.again += 1;
            return;
        }
        if self.written > MOST {
            return;
        }
        self.caught_up();
        self.put(said);
        said.clone_into(&mut self.last);
        if self.written > MOST {
            self.put("The log is full: what comes next is not in it.");
        }
    }

    /// How often the last line came again, once something else is to be written.
    fn caught_up(&mut self) {
        match std::mem::take(&mut self.again) {
            0 => {}
            1 => self.put("(the same again)"),
            n => self.put(&format!("(the same again, {n} times)")),
        }
    }

    /// `said` after the seconds since the log began, its further lines under its first.
    fn put(&mut self, said: &str) {
        let at = self.started.elapsed().as_secs_f64();
        let said = without(said.trim_end(), &self.private).replace('\n', "\n           ");
        let line = format!("{at:9.3}  {said}\n");
        self.written += line.len();
        let _ = self.file.write_all(line.as_bytes());
    }
}

/// What names the player in a path, and what is written in its place: their home folder, and on
/// Linux the folder their disks are mounted in.
fn private() -> Vec<(String, &'static str)> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    home.map_or_else(Vec::new, |home| names_of(&home))
}

fn names_of(home: &Path) -> Vec<(String, &'static str)> {
    let mut names = Vec::new();
    // A home that is the root of everything, as a service's is, names nobody.
    let Some(player) = home.file_name().and_then(|n| n.to_str()) else { return names };
    // Where a link leads to is named as well: /home is one on some systems.
    for home in [Some(home.to_path_buf()), home.canonicalize().ok()].into_iter().flatten() {
        let Some(home) = home.to_str() else { continue };
        let home = home.trim_start_matches(r"\\?\").trim_end_matches(['/', '\\']);
        // As it is, as `{:?}` writes it, and as some programs do on Windows.
        for written in [home.to_owned(), home.replace('\\', r"\\"), home.replace('\\', "/")] {
            if !names.iter().any(|(name, _)| *name == written) {
                names.push((written, "~"));
            }
        }
    }
    for mounts in ["/run/media", "/media"] {
        names.push((format!("{mounts}/{player}"), "(media)"));
    }
    names
}

/// `said` with every one of `private` replaced where it is a whole folder: /home/ann is not in
/// /home/anna. Their case is not looked at, which Windows and macOS leave as it is typed.
fn without(said: &str, private: &[(String, &'static str)]) -> String {
    let mut out = String::with_capacity(said.len());
    let mut rest = said;
    while let Some(c) = rest.chars().next() {
        let named = private.iter().find(|(name, _)| {
            rest.get(..name.len()).is_some_and(|r| r.eq_ignore_ascii_case(name))
                && !rest[name.len()..].starts_with(|c: char| c.is_alphanumeric() || "_-".contains(c))
        });
        match named {
            Some((name, instead)) => {
                out.push_str(instead);
                rest = &rest[name.len()..];
            }
            None => {
                out.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("openparkan-log-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// What was said, without when.
    fn said(path: &Path) -> Vec<String> {
        std::fs::read_to_string(path).unwrap().lines().map(|l| l[11..].to_owned()).collect()
    }

    #[test]
    fn a_run_begins_its_own_log_and_keeps_the_one_before() {
        let dir = folder("runs");
        let path = dir.join("not yet there").join(FILE);
        for run in ["first", "second", "third"] {
            Log::begin(&path, Vec::new()).unwrap().line(run);
        }
        assert_eq!(said(&path), ["third"]);
        assert_eq!(said(&path.with_file_name(PREVIOUS)), ["second"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_fault_of_every_frame_is_one_line_and_its_count() {
        let dir = folder("again");
        let path = dir.join(FILE);
        let mut log = Log::begin(&path, Vec::new()).unwrap();
        for _ in 0..1000 {
            log.line("fault: the same\nas ever");
        }
        assert_eq!(said(&path), ["fault: the same", "as ever"]);
        log.line("another");
        assert_eq!(said(&path), ["fault: the same", "as ever", "(the same again, 999 times)", "another"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_log_fills_up_and_still_takes_the_last_words() {
        let dir = folder("full");
        let path = dir.join(FILE);
        let mut log = Log::begin(&path, Vec::new()).unwrap();
        for n in 0..100_000 {
            log.line(&format!("fault: never the same, {n}"));
        }
        let size = std::fs::metadata(&path).unwrap().len() as usize;
        assert!((MOST..MOST + 200).contains(&size), "{size}");
        assert!(said(&path).last().unwrap().contains("full"));
        log.put("panicked");
        assert_eq!(said(&path).last().unwrap(), "panicked");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_log_that_cannot_be_begun_is_an_error_and_not_a_panic() {
        let dir = folder("none");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("file"), "").unwrap();
        assert!(Log::begin(&dir.join("file").join(FILE), Vec::new()).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_players_home_is_not_named() {
        let ann = names_of(Path::new("/nowhere/ann"));
        let clean = |said: &str| without(said, &ann);
        assert_eq!(clean("game: /nowhere/ann/Games/Parkan"), "game: ~/Games/Parkan");
        assert_eq!(clean("\"/nowhere/ann\", /Nowhere/Ann."), "\"~\", ~.");
        assert_eq!(clean("/nowhere/anna and /nowhere/ann-2"), "/nowhere/anna and /nowhere/ann-2");
        assert_eq!(clean("/run/media/ann/disk and /media/ann/Games"), "(media)/disk and (media)/Games");
        assert_eq!(clean("żółć → /nowhere/ann"), "żółć → ~");
        let anna = names_of(Path::new("/nowhere/Анна"));
        assert_eq!(without("/nowhere/Анна/Паркан", &anna), "~/Паркан");
        assert!(names_of(Path::new("/")).is_empty(), "a root is nobody's");
    }

    /// The paths are text alone here: the home of a Windows player, as it is found in one.
    #[test]
    fn a_home_on_windows_is_known_however_it_is_written() {
        let home = r"C:\Users\Ann Lee";
        let names: Vec<_> =
            [home.to_owned(), home.replace('\\', r"\\"), home.replace('\\', "/")].map(|n| (n, "~")).into();
        let clean = |said: &str| without(said, &names);
        assert_eq!(clean(r"game: c:\users\ann lee\Games"), r"game: ~\Games");
        assert_eq!(clean(&format!("{:?}", r"C:\Users\Ann Lee\Games")), r#""~\\Games""#);
        assert_eq!(clean("C:/Users/Ann Lee/Games"), "~/Games");
    }
}
