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
/// The third chapter's *Interception*.
pub const C03_MISSION_03: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.03";
/// The fourth chapter's *The Dead City*, whose Teleport a console line puts down.
pub const C04_MISSION_02: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.04/Mission.02";

pub fn looks_like_install(path: &Path) -> bool {
    MARKERS.iter().all(|m| resolve(path, m).is_some())
}

/// What every mission is made from: archives that each say in their head how long they are, and the
/// tables the keys are read from.
const ARCHIVES: [&str; 21] = [
    "Material.lib",
    "Palettes.lib",
    "Textures.lib",
    "bases.rlb",
    "behpsp.res",
    "effects.rlb",
    "fortif.rlb",
    "guns.rlb",
    "intsys.rlb",
    "objects.rlb",
    "parts.rlb",
    "sounds.lib",
    "static.rlb",
    "system.rlb",
    "turrets.rlb",
    "voices.lib",
    "weapon.rlb",
    "ui/font.lib",
    "ui/minimap.lib",
    "ui/ui.lib",
    "ui/ui_back.lib",
];
const TABLES: [&str; 3] = ["hero.tbl", "ui_other.man", "addition.man"];

/// What is wrong with the files of the install at `game`, as far as a look at each can tell: those
/// a copy that was broken off, or a download, has left out or cut short.
pub fn damage(game: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for name in ARCHIVES.iter().chain(&TABLES) {
        let whole = match resolve(game, name) {
            None => Err("missing"),
            Some(path) if ARCHIVES.contains(name) => whole_archive(&path),
            Some(_) => Ok(()),
        };
        if let Err(wrong) = whole {
            found.push(format!("{name} is {wrong}"));
        }
    }
    found
}

/// Whether an archive has the bytes its head says it has (docs/01).
fn whole_archive(path: &Path) -> Result<(), &'static str> {
    use std::io::Read;
    let mut head = [0; 16];
    let mut file = std::fs::File::open(path).map_err(|_| "not to be read")?;
    let length = file.metadata().map_err(|_| "not to be read")?.len();
    file.read_exact(&mut head).map_err(|_| "cut short")?;
    let says = u32::from_le_bytes([head[12], head[13], head[14], head[15]]);
    if head[..4] != *b"NRes" {
        return Err("damaged");
    }
    if length < u64::from(says) { Err("cut short") } else { Ok(()) }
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
    fn a_copy_that_was_broken_off_is_told_by_the_files_it_lacks() {
        let game = std::env::temp_dir().join(format!("openparkan-damage-{}", std::process::id()));
        std::fs::create_dir_all(game.join("UI")).unwrap();
        let archive = |says: u32, has: usize| {
            let mut bytes = b"NRes\0\x01\0\0\0\0\0\0".to_vec();
            bytes.extend(says.to_le_bytes());
            bytes.resize(has, 0);
            bytes
        };
        for name in ARCHIVES {
            std::fs::write(game.join(name.replace("ui/", "UI/")), archive(64, 64)).unwrap();
        }
        for name in TABLES {
            std::fs::write(game.join(name), "").unwrap();
        }
        assert_eq!(damage(&game), Vec::<String>::new());
        std::fs::write(game.join("effects.rlb"), archive(64, 40)).unwrap();
        std::fs::write(game.join("guns.rlb"), archive(64, 10)).unwrap();
        std::fs::write(game.join("parts.rlb"), [0; 64]).unwrap();
        std::fs::remove_file(game.join("voices.lib")).unwrap();
        std::fs::remove_file(game.join("addition.man")).unwrap();
        let wrong = [
            "effects.rlb is cut short",
            "guns.rlb is cut short",
            "parts.rlb is damaged",
            "voices.lib is missing",
            "addition.man is missing",
        ];
        assert_eq!(damage(&game), wrong);
        std::fs::remove_dir_all(&game).unwrap();
    }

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
