//! The missions the menus list (docs/34, "`MISSIONS/dispatcher.ini`, and how the lists are
//! built"): the directories walked by number, each named by the first line of its `descr`.

use std::path::Path;

use parkan_formats::gamedir;

use crate::briefing::{DESCRIPTION, title};

const CAMPAIGNS: &str = "MISSIONS/CAMPAIGN/CAMPAIGN.";
const SINGLES: &str = "MISSIONS/Single.";
/// The numbers are written in two digits.
const MOST: u32 = 99;

/// A mission a menu starts: its name and its directory, relative to the install.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mission {
    pub name: String,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Campaign {
    pub name: String,
    pub missions: Vec<Mission>,
}

/// What the menus list.
///
/// STAND-IN: docs/34-progression.md#missionsdispatcherini-and-how-the-lists-are-built--read-and-measured
/// -- every campaign and mission is open, as `[COMMON] ALL_AVAILABLE` has them: the player's
/// progress is neither kept nor read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Missions {
    pub campaigns: Vec<Campaign>,
    pub singles: Vec<Mission>,
}

/// Where a mission stands in the lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Mission `.1` of campaign `.0`.
    Campaign(usize, usize),
    Single(usize),
}

/// The directories `stem` and a two-digit number name, from `first` up to the first whose
/// `descr` will not open.
fn walk(game: &Path, stem: &str, first: u32) -> Vec<Mission> {
    (first..=MOST)
        .map(|n| format!("{stem}{n:02}"))
        .map_while(|path| {
            let dir = gamedir::resolve(game, &path)?;
            gamedir::resolve(&dir, DESCRIPTION)?;
            Some(Mission { name: title(&dir).trim().to_owned(), path })
        })
        .collect()
}

impl Missions {
    /// The campaigns from 0, the missions of each and the single missions from 1.
    pub fn open(game: &Path) -> Missions {
        let campaigns = walk(game, CAMPAIGNS, 0)
            .into_iter()
            .map(|c| Campaign { missions: walk(game, &format!("{}/Mission.", c.path), 1), name: c.name })
            .collect();
        Missions { campaigns, singles: walk(game, SINGLES, 1) }
    }

    /// Where the mission at `path` is listed, whatever its case and slashes.
    pub fn place(&self, path: &str) -> Option<Place> {
        let key = |p: &str| p.replace('\\', "/").trim_matches('/').to_ascii_lowercase();
        let wanted = key(path);
        let at = |list: &[Mission]| list.iter().position(|m| key(&m.path) == wanted);
        self.campaigns
            .iter()
            .enumerate()
            .find_map(|(c, campaign)| at(&campaign.missions).map(|m| Place::Campaign(c, m)))
            .or_else(|| at(&self.singles).map(Place::Single))
    }
}
