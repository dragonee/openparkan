//! Where the stores that sell the game put it: Steam's libraries and GOG's folders.
//!
//! Steam has the game for Windows alone, so elsewhere its library is one filled through Proton,
//! or by hand; and the stores are read on every system, since a folder that is not there costs
//! nothing to ask about.

use std::path::{Path, PathBuf};

/// Every folder a store keeps on this computer that may be the game, for the caller to tell by
/// what is in it: a store's own name for the game is not relied on.
pub fn folders() -> Vec<PathBuf> {
    let mut found = registered_games();
    for library in steam_libraries(&steam_roots()) {
        found.extend(children(&library.join("steamapps").join("common")));
    }
    for shelf in shelves() {
        found.extend(children(&shelf));
    }
    found
}

/// The folders in `dir`, by name; none if it is not there or not readable.
pub fn children(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut found: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    found.sort();
    found
}

fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Where Steam itself is installed, or would be.
fn steam_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if cfg!(windows) {
        roots.extend(registered_steam());
        for name in ["ProgramFiles(x86)", "ProgramFiles"] {
            roots.extend(var(name).map(|p| p.join("Steam")));
        }
    } else if let Some(home) = var("HOME") {
        let places: &[&str] = if cfg!(target_os = "macos") {
            &["Library/Application Support/Steam"]
        } else {
            // Its own, the distribution's, and the Flatpak's and the Snap's.
            &[
                ".local/share/Steam",
                ".steam/steam",
                ".var/app/com.valvesoftware.Steam/.local/share/Steam",
                "snap/steam/common/.local/share/Steam",
            ]
        };
        roots.extend(places.iter().map(|p| home.join(p)));
    }
    roots
}

/// The libraries of the Steams at `roots`: each of them, and those its `libraryfolders.vdf`
/// names, which may be on another disk.
fn steam_libraries(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for root in roots {
        let list = root.join("steamapps").join("libraryfolders.vdf");
        let text = std::fs::read(list).unwrap_or_default();
        let named = named_libraries(&String::from_utf8_lossy(&text));
        for library in std::iter::once(root.clone()).chain(named) {
            if !found.contains(&library) {
                found.push(library);
            }
        }
    }
    found
}

/// The libraries a `libraryfolders.vdf` names: the value of every `"path"`, or of a number in
/// the files Steam wrote before 2021, which have no more than that.
fn named_libraries(text: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for line in text.lines() {
        // `"key"  "value"`, a backslash in the value written twice.
        let parts: Vec<&str> = line.trim().splitn(4, '"').collect();
        let &[_, key, _, value] = parts.as_slice() else { continue };
        let Some(value) = value.strip_suffix('"') else { continue };
        let value = value.replace("\\\\", "\\");
        let numbered = !key.is_empty() && key.bytes().all(|b| b.is_ascii_digit());
        // The apps of a library are numbers too, with their sizes.
        if key.eq_ignore_ascii_case("path") || numbered && value.contains(['/', '\\']) {
            found.push(PathBuf::from(value));
        }
    }
    found
}

/// The folders GOG's installers and the launchers that run them put games side by side in.
fn shelves() -> Vec<PathBuf> {
    if cfg!(windows) {
        let mut found = vec![PathBuf::from("C:/GOG Games"), PathBuf::from("C:/Games")];
        for name in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Some(programs) = var(name) {
                found.extend([programs.join("GOG Galaxy").join("Games"), programs]);
            }
        }
        return found;
    }
    let places = ["GOG Games", "Games", "Games/Heroic", ".wine/drive_c/GOG Games"];
    var("HOME").map(|home| places.iter().map(|p| home.join(p)).collect()).unwrap_or_default()
}

/// Where Windows has it that Steam is.
#[cfg(windows)]
fn registered_steam() -> Option<PathBuf> {
    let key = windows_registry::CURRENT_USER.open("Software\\Valve\\Steam").ok()?;
    key.get_string("SteamPath").ok().map(PathBuf::from)
}

#[cfg(not(windows))]
fn registered_steam() -> Option<PathBuf> {
    None
}

/// Where Windows has it that each game of GOG's is.
#[cfg(windows)]
fn registered_games() -> Vec<PathBuf> {
    let games = "SOFTWARE\\WOW6432Node\\GOG.com\\Games";
    let Ok(key) = windows_registry::LOCAL_MACHINE.open(games) else { return Vec::new() };
    let Ok(ids) = key.keys() else { return Vec::new() };
    ids.filter_map(|id| key.open(&id).ok()?.get_string("path").ok()).map(PathBuf::from).collect()
}

#[cfg(not(windows))]
fn registered_games() -> Vec<PathBuf> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steams_list_names_its_libraries_and_not_its_apps() {
        let now = r#"
"libraryfolders"
{
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam"
		"label"		""
		"apps"
		{
			"953820"		"412345678"
		}
	}
	"1"
	{
		"path"		"D:\\Games\\Steam Library"
	}
}
"#;
        let libraries = ["C:\\Program Files (x86)\\Steam", "D:\\Games\\Steam Library"].map(PathBuf::from);
        assert_eq!(named_libraries(now), libraries);
        let before = "\"LibraryFolders\"\n{\n\t\"TimeNextStatsReport\"\t\t\"1600000000\"\n\t\"1\"\t\t\"/mnt/games\"\n}\n";
        assert_eq!(named_libraries(before), [PathBuf::from("/mnt/games")]);
        assert!(named_libraries("").is_empty());
    }

    #[test]
    fn a_library_on_another_disk_is_found_through_steams_own_list() {
        let dir = std::env::temp_dir().join(format!("openparkan-steam-{}", std::process::id()));
        let (steam, other) = (dir.join("Steam"), dir.join("other disk"));
        std::fs::create_dir_all(steam.join("steamapps")).unwrap();
        let list = format!("\"path\"\t\t\"{}\"\n", other.display().to_string().replace('\\', "\\\\"));
        std::fs::write(steam.join("steamapps").join("libraryfolders.vdf"), list).unwrap();
        assert_eq!(steam_libraries(&[steam.clone(), dir.join("none")]), [steam, other, dir.join("none")]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
