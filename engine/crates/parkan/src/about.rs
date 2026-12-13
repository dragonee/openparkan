//! What a report has to say of the computer and of how the program was started, for the head of
//! the log, and what the libraries under the program say when they are in trouble.

use parkan_formats::{fault, note};

/// Begin the log and write its head. A log that cannot be had is said and gone without.
pub fn open_log() {
    if let Err(e) = parkan_formats::log::open() {
        fault!("no log: {e}");
        crate::notice::cannot_write(&e.to_string());
    }
    note!("openparkan {}", crate::VERSION);
    note!("{}, {}", system(), std::env::consts::ARCH);
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    note!("command line: {}", if args.is_empty() { "nothing".to_owned() } else { format!("{args:?}") });
    // A library's own words, such as why a graphics driver was passed over.
    static LIBRARIES: Libraries = Libraries;
    if log::set_logger(&LIBRARIES).is_ok() {
        log::set_max_level(log::LevelFilter::Warn);
    }
}

struct Libraries;

impl log::Log for Libraries {
    fn enabled(&self, about: &log::Metadata) -> bool {
        about.level() <= log::Level::Warn
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            note!("{} of {}: {}", record.level(), record.target(), record.args());
        }
    }

    fn flush(&self) {}
}

/// The graphics card, what drives it and through what.
pub fn graphics(gpu: &wgpu::AdapterInfo) -> String {
    let driver = [gpu.driver.trim(), gpu.driver_info.trim()].map(str::to_owned);
    let driver = driver.into_iter().filter(|d| !d.is_empty()).collect::<Vec<_>>().join(" ");
    let driver = if driver.is_empty() { "the system's".to_owned() } else { driver };
    format!("graphics: {} ({:?}), through {:?}, driver {driver}", gpu.name, gpu.device_type, gpu.backend)
}

/// The system and its version, as far as it says.
#[cfg(target_os = "macos")]
fn system() -> String {
    let file = "/System/Library/CoreServices/SystemVersion.plist";
    let text = std::fs::read_to_string(file).unwrap_or_default();
    format!("macOS {}", plist_value(&text, "ProductVersion").unwrap_or("of no known version"))
}

/// The string after `key` in the text of a property list.
#[cfg(any(target_os = "macos", test))]
fn plist_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let after = text.split_once(&format!("<key>{key}</key>"))?.1;
    Some(after.split_once("<string>")?.1.split_once("</string>")?.0)
}

#[cfg(windows)]
fn system() -> String {
    let key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let Ok(key) = windows_registry::LOCAL_MACHINE.open(key) else { return "Windows".to_owned() };
    let value = |name: &str| key.get_string(name).unwrap_or_default();
    let build = value("CurrentBuild");
    // Windows 11 goes on calling itself 10 in there.
    let name = if build.parse().is_ok_and(|b: u32| b >= 22000) { "11" } else { "10 or older" };
    format!("Windows {name} {} (build {build})", value("DisplayVersion"))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn system() -> String {
    let text = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let name = os_release_name(&text).unwrap_or("of no known distribution");
    // The desktop, and whether it is on X11 or Wayland.
    let session = ["XDG_CURRENT_DESKTOP", "XDG_SESSION_TYPE"].into_iter().flat_map(std::env::var);
    std::iter::once(format!("Linux, {name}")).chain(session).collect::<Vec<_>>().join(", ")
}

/// What an `os-release` calls its system.
#[cfg(any(not(any(windows, target_os = "macos")), test))]
fn os_release_name(text: &str) -> Option<&str> {
    text.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).map(|name| name.trim_matches(['"', '\'']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_system_is_named_by_its_own_files() {
        let plist = "<key>ProductName</key>\n\t<string>macOS</string>\n\t<key>ProductVersion</key>\n\t<string>15.2</string>";
        assert_eq!(plist_value(plist, "ProductVersion"), Some("15.2"));
        assert_eq!(plist_value("", "ProductVersion"), None);
        let release = "NAME=\"Ubuntu\"\nPRETTY_NAME=\"Ubuntu 22.04.5 LTS\"\nID=ubuntu\n";
        assert_eq!(os_release_name(release), Some("Ubuntu 22.04.5 LTS"));
        assert_eq!(os_release_name("PRETTY_NAME=SteamOS"), Some("SteamOS"));
        assert!(system().contains(|c: char| c.is_ascii_digit()) || !cfg!(target_os = "macos"));
    }
}
