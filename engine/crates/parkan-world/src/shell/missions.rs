//! The missions the menus list (docs/34, "`MISSIONS/dispatcher.ini`, and how the lists are
//! built"): the directories walked by number, each named by the first line of its `descr`, and
//! open as the one before it is won.

use std::collections::BTreeSet;
use std::path::Path;

use parkan_formats::gamedir;

use crate::briefing::{DESCRIPTION, title};
use crate::settings::value_in;

/// The file a win is written to, relative to the install, its section of won missions, and the
/// key that opens everything.
pub const DISPATCHER: &str = "MISSIONS/dispatcher.ini";
pub const COMPLETE: &str = "COMPLETE";
const COMMON: &str = "COMMON";
const ALL_AVAILABLE: &str = "ALL_AVAILABLE";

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

/// The key a mission's win is kept under: its path with every character that is no letter or
/// digit an underscore, the slash after its last part with them (`iron3d.dll:0x10022ce0`).
pub fn key(path: &str) -> String {
    let path = path.trim_matches(['/', '\\']).to_ascii_lowercase();
    path.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).chain(['_']).collect()
}

/// The missions the player has won, as `MISSIONS/dispatcher.ini` keeps them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wins {
    won: BTreeSet<String>,
    /// `[COMMON] ALL_AVAILABLE`: everything is taken as won.
    pub all: bool,
}

impl Wins {
    /// What the `text` of a `dispatcher.ini` keeps.
    pub fn of(text: &str) -> Wins {
        let on = |v: &str| v.trim().parse::<i64>().is_ok_and(|v| v != 0);
        let mut won = BTreeSet::new();
        let mut inside = false;
        for line in text.lines().map(str::trim) {
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                inside = name.eq_ignore_ascii_case(COMPLETE);
            } else if inside
                && let Some((key, value)) = line.split_once('=')
                && on(value)
            {
                won.insert(key.trim().to_ascii_lowercase());
            }
        }
        Wins { won, all: value_in(text, COMMON, ALL_AVAILABLE).is_some_and(|v| on(&v)) }
    }

    /// The mission at `path` is won.
    pub fn add(&mut self, path: &str) {
        self.won.insert(key(path));
    }

    fn has(&self, mission: &Mission) -> bool {
        self.all || self.won.contains(&key(&mission.path))
    }

    fn whole(&self, campaign: &Campaign) -> bool {
        campaign.missions.iter().all(|m| self.has(m))
    }
}

/// What the menus list, and what of it the player has won.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Missions {
    pub campaigns: Vec<Campaign>,
    pub singles: Vec<Mission>,
    pub wins: Wins,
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
    /// The campaigns from 0, the missions of each and the single missions from 1, with `wins`.
    pub fn open(game: &Path, wins: Wins) -> Missions {
        let campaigns = walk(game, CAMPAIGNS, 0)
            .into_iter()
            .map(|c| Campaign { missions: walk(game, &format!("{}/Mission.", c.path), 1), name: c.name })
            .collect();
        Missions { campaigns, singles: walk(game, SINGLES, 1), wins }
    }

    /// Whether campaign `c` is open: the first is, and one after it once every mission of every
    /// campaign before it is won (`0x100227d5`, `0x10022998`).
    pub fn campaign_open(&self, c: usize) -> bool {
        self.campaigns.get(..c).is_some_and(|before| before.iter().all(|b| self.wins.whole(b)))
    }

    /// Whether mission `m` of campaign `c` is open once its campaign is: the first is, and one
    /// after it once every one before it is won (`0x1002225f`, `0x100223ca`). The single missions
    /// are always open (`0x10028fab`).
    pub fn mission_open(&self, c: usize, m: usize) -> bool {
        let missions = self.campaigns.get(c).map(|c| &c.missions);
        missions.and_then(|all| all.get(..m)).is_some_and(|before| before.iter().all(|b| self.wins.has(b)))
    }

    /// The mission of campaign `c` to play next: the last open one, or the first where all are won.
    pub fn next_in(&self, c: usize) -> Option<usize> {
        let missions = &self.campaigns.get(c)?.missions;
        missions.iter().position(|m| !self.wins.has(m)).or((!missions.is_empty()).then_some(0))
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
