//! Finding a Parkan: Iron Strategy install.

use std::path::{Path, PathBuf};

pub const ENV_VAR: &str = "PARKAN_DIR";

/// What must all be present for a directory to be an install.
pub const MARKERS: [&str; 3] = ["Textures.lib", "MISSIONS", "DATA"];

/// Mission 01, *Line of Fire*: the first campaign mission.
pub const MISSION_01: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01";
pub const MISSION_02: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.02";
pub const MISSION_03: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.03";
pub const MISSION_04: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.04";
/// The first chapter's *The Arrival*, *Outflanking Maneuver* and *Teleport*.
pub const C01_MISSION_02: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.02";
pub const C01_MISSION_03: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.03";
pub const C01_MISSION_04: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.04";
/// The second chapter's *The Iron Monster*.
pub const C02_MISSION_01: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.02/Mission.01";
/// The second chapter's *Ballen's Crossing*.
pub const C02_MISSION_02: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.02/Mission.02";
/// The second chapter's *The Lost Key*.
pub const C02_MISSION_03: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.02/Mission.03";
/// The second chapter's *The Last Bastion*, whose gorge is spanned by two energy bridges.
pub const C02_MISSION_04: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.02/Mission.04";
/// The third chapter's first mission.
pub const C03_MISSION_01: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.01";
/// The third chapter's *The Convoy*.
pub const C03_MISSION_02: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.02";
/// The fourth chapter's *The Dead City*, whose Teleport a console line puts down.
pub const C04_MISSION_02: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.04/Mission.02";

pub fn looks_like_install(path: &Path) -> bool {
    MARKERS.iter().all(|m| resolve(path, m).is_some())
}

/// The install's own folder name in the stores that sell it.
const NAME: &str = "Parkan Iron Strategy";

/// The file in the player's own folder that holds the install they chose, as one line. It is
/// the engine's, not one of the game's.
const CHOSEN: &str = "game-folder.txt";

/// The install: `explicit` and nothing else when it is given; else `$PARKAN_DIR`, the folder
/// the player chose before, one beside the program or this repository, or a store's.
pub fn find(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(dir) = explicit {
        return looks_like_install(dir).then(|| dir.to_path_buf());
    }
    let named = std::env::var_os(ENV_VAR).map(PathBuf::from);
    let near = [named, chosen()].into_iter().flatten().chain(beside());
    near.into_iter()
        .find(|c| looks_like_install(c))
        .or_else(|| crate::stores::folders().into_iter().find(|c| looks_like_install(c)))
}

/// Where the program may have been put beside the game: in its folder, or next to it.
fn beside() -> Vec<PathBuf> {
    // An AppImage runs from where it is mounted, and says where its file is.
    let file = std::env::var_os("APPIMAGE").map(PathBuf::from).or_else(|| std::env::current_exe().ok());
    let mut found = Vec::new();
    if let Some(dir) = file.as_deref().and_then(Path::parent) {
        found.extend([dir.to_path_buf(), dir.join(NAME), dir.join("..").join(NAME)]);
    }
    found.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..").join(NAME));
    found
}

/// The folder the player chose before, if they did.
fn chosen() -> Option<PathBuf> {
    let text = std::fs::read_to_string(crate::userdir::resolve(CHOSEN)?).ok()?;
    let line = text.lines().next()?.trim();
    (!line.is_empty()).then(|| PathBuf::from(line))
}

/// Keep `game` as the folder the player chose, for [`find`] from now on.
pub fn choose(game: &Path) -> std::io::Result<()> {
    let refuse = |what| std::io::Error::new(std::io::ErrorKind::InvalidInput, what);
    let name = game.to_str().ok_or_else(|| refuse("the folder's name is not text"))?;
    let file =
        crate::userdir::resolve(CHOSEN).ok_or_else(|| refuse("the system names no folder to keep it in"))?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(file, format!("{name}\n"))
}

/// The install a person means by `picked`: that folder, one it is inside — they opened the
/// install and went on into it — or one inside it, down to a Steam folder's own games.
pub fn install_at(picked: &Path) -> Option<PathBuf> {
    let up = picked.ancestors().map(Path::to_path_buf);
    up.chain(crate::stores::children(picked))
        .chain(crate::stores::children(&picked.join("common")))
        .chain(crate::stores::children(&picked.join("steamapps").join("common")))
        .find(|p| looks_like_install(p))
}

/// A file inside the install, matching each path component without regard to
/// case, as the game's own lookups do.
pub fn resolve(game: &Path, relative: &str) -> Option<PathBuf> {
    let mut at = game.to_path_buf();
    for part in relative.split(['/', '\\']).filter(|p| !p.is_empty()) {
        let exact = at.join(part);
        if exact.exists() {
            at = exact;
            continue;
        }
        at = std::fs::read_dir(&at)
            .ok()?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(part)))?;
    }
    Some(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_picked_above_or_inside_the_install_leads_to_it() {
        let dir = std::env::temp_dir().join(format!("openparkan-pick-{}", std::process::id()));
        let game = dir.join("Steam/steamapps/common").join(NAME);
        // A copy off the disc may have its names in another case.
        for folder in ["Missions/CAMPAIGN", "DATA", "textures.LIB"] {
            std::fs::create_dir_all(game.join(folder)).unwrap();
        }
        std::fs::create_dir_all(dir.join("Steam/steamapps/common/Another Game")).unwrap();
        for picked in ["Steam", "Steam/steamapps", "Steam/steamapps/common"] {
            assert_eq!(install_at(&dir.join(picked)), Some(game.clone()), "{picked}");
        }
        assert_eq!(install_at(&game), Some(game.clone()));
        assert_eq!(install_at(&game.join("Missions/CAMPAIGN")), Some(game.clone()));
        assert_eq!(install_at(&dir.join("Steam/steamapps/common/Another Game")), None);
        assert_eq!(find(Some(&game)), Some(game.clone()));
        assert_eq!(find(Some(&dir)), None, "a folder that is named is not looked past");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
