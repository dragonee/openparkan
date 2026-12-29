//! The game's menus, its *shell*: the pages from the main menu to a mission's row, the options,
//! and the wipe and the loading screen between them and a mission. See `docs/43-shell.md`.
//!
//! A [`Shell`] is told the cursor, the buttons and the keys and gives [`Event`]s back; it opens
//! no file, makes no sound and draws nothing itself ([`draw`]).

use std::collections::BTreeMap;

pub mod controls;
pub mod credits;
pub mod draw;
pub mod loading;
pub mod missions;
pub mod video;
pub mod wipe;

use missions::{Missions, Place};
pub use video::{Picture, Video};
use wipe::Wipe;

/// The menus' resources and the parts their controls are built from.
pub const RESOURCES: &str = "ui/menu_resources.cfg";
pub const PARTS: &str = "ui/shell_ctrls.cfg";

/// A control's height, and the gaps from one to the next: a row to a row, and the wider one
/// after a title and before the last (`0x1c` and `0x1f`).
pub const ROW_HEIGHT: f32 = 25.0;
const ROW: f32 = 28.0;
const GAP: f32 = 31.0;
/// A row's end, lamp and all; an icon's width and the step from one to the next; and a stub's
/// width (`ui/shell_ctrls.cfg`).
pub const ENDING: f32 = 58.0;
pub const ICON: f32 = 34.0;
pub const STUB: f32 = 17.0;
/// The most rows a list shows at once: those its frame, y 42 to 269, has room for.
pub const LIST_ROWS: usize = 6;

/// `focus_flash_interval` and `volume_scroll_interval`, in ms, and what a volume moves by.
const FLASH_MS: f64 = 250.0;
const SCROLL_MS: f64 = 100.0;
const VOLUME_STEP: i32 = 1;

/// What a slot with no save is called (`save/saveslots.cfg`).
pub const EMPTY: &str = "empty";

/// The sounds, as `ui/menu_resources.cfg` names them.
pub const SOUND_START: &str = "MISSION_START";
pub const SOUND_CLICK: &str = "BUTTON_CLICK";
pub const SOUND_HILIGHT: &str = "HILIGHT";
pub const SOUND_CHECK: &str = "CHECKBOX";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Main,
    Start,
    Campaigns,
    /// The missions of the campaign at that index.
    Missions(usize),
    Singles,
    /// The saved games.
    Load,
    Options,
    Video,
    Audio,
    /// *Customize controls*.
    Controls,
    Credits,
    Quit,
}

/// A slot of the saved games, as *Load game* lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Slot {
    pub text: String,
    /// There is a save in it to load.
    pub filled: bool,
}

/// What the player sets in the menus. The volumes are per cent (`Iron_3D.ini`'s `SFX_VOLUME`
/// and `CD_VOLUME`, which the game divides by 100, `0x1005ba73`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// `GAME_LEVEL`: 0 easy, 1 normal, 2 hard.
    pub level: usize,
    pub sounds: u8,
    pub music: u8,
    /// `PLAY_CD_MUSIC`.
    pub play_music: bool,
}

/// What a menu asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Play one of the sounds.
    Sound(&'static str),
    /// These volumes and this music from now on, kept or not.
    Hear(Settings),
    /// The player has chosen these: keep them.
    Keep(Settings),
    /// The same of these keys.
    KeepKeys(Box<crate::keys::Keys>),
    /// This window and this picture from now on, kept or not.
    See(Picture),
    /// The player has chosen these: keep them.
    KeepPicture(Picture),
    /// The screen is black: start the mission at that path, relative to the install.
    Start(String),
    /// The screen is black: load the save in that slot.
    Load(usize),
    /// The screen is black: leave the program.
    Quit,
}

/// What a press on a control does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    Go(Screen),
    Level(i32),
    Sounds(i32),
    Music(i32),
    PlayMusic,
    Start(String),
    Load(usize),
    Scroll(i32),
    KeepAudio,
    DropAudio,
    /// One of the *Customize controls*.
    Keys(controls::Do),
    /// One of the *Video options*.
    Video(video::Set),
    Quit,
}

/// How a row is built.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Button,
    /// Arrows either side of a choice; an arrow with no act is at its end.
    Pick {
        left: Option<Act>,
        right: Option<Act>,
    },
    /// The same with a bar filled to a share of it behind the words.
    Level {
        share: f32,
        left: Option<Act>,
        right: Option<Act>,
    },
    Check {
        on: bool,
    },
    /// A command and the key it has: none, and it is `lost`; a new one is waited for, and it is
    /// `asked`.
    Key {
        key: String,
        lost: bool,
        asked: bool,
    },
    /// The icons at the title's right end that pick a set of commands.
    Tabs(Vec<controls::Tab>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub kind: Kind,
    pub y: f32,
    pub text: String,
    /// What pressing it does; of an enabled pick, nothing.
    pub act: Option<Act>,
    /// Greyed out when not.
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    /// Its part's name in `ui/shell_ctrls.cfg`, less its state.
    pub name: &'static str,
    /// What pressing it does, or greyed out.
    pub act: Option<Act>,
}

/// The row of icons a page ends with.
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub y: f32,
    /// From the left end on, and from the right end back.
    pub left: Vec<Icon>,
    pub right: Vec<Icon>,
}

/// A screen laid out on the 640 × 480 page, built anew whenever it is asked for.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// The background's name in `ui/menu_resources.cfg`, less its part.
    pub background: &'static str,
    /// Where its controls start and end across.
    pub x: [f32; 2],
    pub title: String,
    pub title_y: f32,
    pub rows: Vec<Row>,
    pub bar: Option<Bar>,
}

/// Which part of a row the cursor is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Middle,
    Left,
    Right,
    /// One of the title's icons, from the left.
    Tab(usize),
}

/// The control the cursor or the keys are on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Row(usize, Part),
    /// An icon, counted from the left end (`false`) or the right.
    Icon(bool, usize),
}

impl Page {
    /// An icon's left edge.
    pub fn icon_x(&self, right: bool, n: usize) -> f32 {
        let [x0, x1] = self.x;
        if right { x1 - ENDING - ICON * (n as f32 + 1.0) } else { x0 + ENDING + (ICON - 1.0) * n as f32 }
    }

    /// The left edge of the `n`th of the title's `count` icons (`0x1001e8d0`).
    pub fn tab_x(&self, count: usize, n: usize) -> f32 {
        self.x[1] - ENDING - ICON * (count - n) as f32
    }

    fn icon(&self, right: bool, n: usize) -> Option<&Icon> {
        let bar = self.bar.as_ref()?;
        if right { bar.right.get(n) } else { bar.left.get(n) }
    }

    /// The enabled control at a point of the page.
    pub fn hit(&self, [x, y]: [f32; 2]) -> Option<Focus> {
        let inside = |top: f32| (top..top + ROW_HEIGHT).contains(&y);
        let [x0, x1] = self.x;
        if let Some(n) = self.rows.iter().position(|r| inside(r.y)) {
            let row = &self.rows[n];
            if !row.enabled || !(x0..x1).contains(&x) {
                return None;
            }
            let arrow = |left: f32| (left..left + ICON).contains(&x);
            let part = match &row.kind {
                Kind::Pick { left, right } | Kind::Level { left, right, .. } => {
                    if left.is_some() && arrow(x0 + ENDING) {
                        Part::Left
                    } else if right.is_some() && arrow(x1 - ENDING - ICON) {
                        Part::Right
                    } else {
                        Part::Middle
                    }
                }
                Kind::Button | Kind::Check { .. } | Kind::Key { .. } => Part::Middle,
                Kind::Tabs(tabs) => Part::Tab((0..tabs.len()).find(|&n| arrow(self.tab_x(tabs.len(), n)))?),
            };
            return Some(Focus::Row(n, part));
        }
        let bar = self.bar.as_ref().filter(|b| inside(b.y))?;
        [(false, bar.left.len()), (true, bar.right.len())]
            .into_iter()
            .flat_map(|(right, count)| (0..count).map(move |n| (right, n)))
            .find(|&(right, n)| {
                let left = self.icon_x(right, n);
                (left..left + ICON).contains(&x) && self.icon(right, n).is_some_and(|i| i.act.is_some())
            })
            .map(|(right, n)| Focus::Icon(right, n))
    }

    /// What pressing a control does.
    pub fn act(&self, focus: Focus) -> Option<Act> {
        match focus {
            Focus::Row(n, part) => {
                let row = self.rows.get(n).filter(|r| r.enabled)?;
                match (&row.kind, part) {
                    (Kind::Pick { left, .. } | Kind::Level { left, .. }, Part::Left) => left.clone(),
                    (Kind::Pick { right, .. } | Kind::Level { right, .. }, Part::Right) => right.clone(),
                    (Kind::Tabs(_), Part::Tab(n)) => Some(Act::Keys(controls::Do::Set(n))),
                    _ => row.act.clone(),
                }
            }
            Focus::Icon(right, n) => self.icon(right, n)?.act.clone(),
        }
    }

    /// Every enabled control from the top, the order the keys walk them in.
    fn controls(&self) -> Vec<Focus> {
        let walked = |r: &Row| r.enabled && !matches!(r.kind, Kind::Tabs(_));
        let rows = self.rows.iter().enumerate().filter(|(_, r)| walked(r));
        let mut out: Vec<Focus> = rows.map(|(n, _)| Focus::Row(n, Part::Middle)).collect();
        if let Some(bar) = &self.bar {
            let on = |list: &[Icon]| -> Vec<usize> {
                (0..list.len()).filter(|&n| list[n].act.is_some()).collect()
            };
            out.extend(on(&bar.left).into_iter().map(|n| Focus::Icon(false, n)));
            out.extend(on(&bar.right).into_iter().rev().map(|n| Focus::Icon(true, n)));
        }
        out
    }
}

/// A key the menus take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Escape,
}

/// The mission the menus come back from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Played<'a> {
    pub path: &'a str,
    /// It was won, and what comes after it is what the player is taken to want next.
    pub onward: bool,
}

/// What the screen going black leads to.
#[derive(Clone, Debug, PartialEq, Eq)]
enum After {
    Start(String),
    Load(usize),
    Quit,
}

pub struct Shell {
    strings: BTreeMap<u32, String>,
    missions: Missions,
    slots: Vec<Slot>,
    pub video: Video,
    /// What is in force, and what the *Audio options* have it at while they are open.
    settings: Settings,
    heard: Settings,
    controls: controls::Controls,
    credits: credits::Credits,
    /// What the *Video options* have [`Video::picture`] at while they are open.
    seen: Picture,
    screen: Screen,
    /// The first row of a list that is shown.
    first: usize,
    focus: Option<Focus>,
    /// When the focus came to it, which its lamps flash from.
    since: f64,
    /// The control held down, and when it next moves its volume if it is an arrow.
    pressed: Option<Focus>,
    next: f64,
    wipe: Wipe,
    wiping: Option<f64>,
    after: Option<After>,
    now: f64,
    events: Vec<Event>,
}

impl Shell {
    /// The menus as they open at `now`, in ms: the main menu, or after the mission `played` the
    /// list it is in, on its row, as the shell made afresh after a game goes to it
    /// (`0x10009980`). It opens out of black, by the `pick`th wipe, to its sound (`0x10007056`–
    /// `0x100070f2`).
    ///
    /// DEPARTURE: docs/34-progression/evidence/objectives.md#the-two-branches-and-what-leads-to-the-next-mission
    /// -- the game comes back to the row just played whatever came of it, neither branch adding
    /// one. Here a mission of a campaign that was won comes back to the next one's row, and the
    /// last of a campaign to the campaigns, on the next one's, so that Enter goes on.
    pub fn new(
        strings: BTreeMap<u32, String>,
        missions: Missions,
        settings: Settings,
        video: Video,
        played: Option<Played>,
        pick: usize,
        now: f64,
    ) -> Shell {
        let place = played.and_then(|p| missions.place(p.path));
        let onward = played.is_some_and(|p| p.onward);
        let count = |c: usize| missions.campaigns.get(c).map_or(0, |c| c.missions.len());
        let (screen, row) = match place {
            Some(Place::Campaign(c, m)) if onward && m + 1 < count(c) && missions.mission_open(c, m + 1) => {
                (Screen::Missions(c), Some(m + 1))
            }
            Some(Place::Campaign(c, m)) if onward && m + 1 == count(c) && missions.campaign_open(c + 1) => {
                // After the last campaign the list is come back to on its own row.
                (Screen::Campaigns, Some((c + 1).min(missions.campaigns.len() - 1)))
            }
            Some(Place::Campaign(c, m)) => (Screen::Missions(c), Some(m)),
            Some(Place::Single(m)) => (Screen::Singles, Some(m)),
            None => (Screen::Main, None),
        };
        let first = row.map_or(0, |r| r.saturating_sub(LIST_ROWS - 1));
        Shell {
            strings,
            missions,
            seen: video.picture,
            slots: Vec::new(),
            video,
            settings,
            heard: settings,
            controls: controls::Controls::default(),
            credits: credits::Credits::default(),
            screen,
            first,
            focus: row.map(|r| Focus::Row(r - first, Part::Middle)),
            since: now,
            pressed: None,
            next: 0.0,
            wipe: Wipe::opening(pick),
            wiping: Some(now),
            after: None,
            now,
            events: vec![Event::Sound(SOUND_START)],
        }
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    /// Show `screen` at once.
    pub fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.first = 0;
        self.focus = None;
        self.pressed = None;
        self.heard = self.settings;
        self.seen = self.video.picture;
        if screen == Screen::Credits {
            self.credits.open();
        }
    }

    /// The text *Credits* scrolls ([`credits::TEXT`]); without it the row is greyed out.
    pub fn set_credits(&mut self, text: String) {
        self.credits = credits::Credits::new(text);
    }

    /// The text cut for a screen, as [`credits::Credits::lay`] does.
    pub fn lay_credits(&mut self, font: &crate::text::GameFont, fit: draw::Fit) {
        self.credits.lay(font, fit);
    }

    /// The saved games, for *Load game* to list.
    pub fn set_slots(&mut self, slots: Vec<Slot>) {
        self.slots = slots;
    }

    pub fn settings(&self) -> Settings {
        self.settings
    }

    pub fn strings(&self) -> &BTreeMap<u32, String> {
        &self.strings
    }

    pub fn focus(&self) -> Option<Focus> {
        self.focus
    }

    /// `iron3d.dll`'s string `id`, or `own` without it.
    fn word(&self, id: u32, own: &str) -> String {
        self.strings.get(&id).map_or(own, String::as_str).to_owned()
    }

    /// Rows under a title at `top`, one after the other, and where the next control goes after
    /// the wider gap.
    fn rows(&self, top: f32, rows: Vec<(Kind, String, Option<Act>)>) -> (Vec<Row>, f32) {
        let count = rows.len() as f32;
        let rows = rows
            .into_iter()
            .enumerate()
            .map(|(n, (kind, text, act))| Row {
                enabled: act.is_some(),
                kind,
                y: top + GAP + ROW * n as f32,
                text,
                act,
            })
            .collect();
        (rows, top + GAP + ROW * (count - 1.0) + GAP)
    }

    /// The screen as it is now.
    pub fn page(&self) -> Page {
        let button = |text: String, act: Option<Act>| (Kind::Button, text, act);
        let go = |s: Screen| Some(Act::Go(s));
        let back = |act: Act| vec![Icon { name: "back_button", act: Some(act) }];
        match self.screen {
            Screen::Controls => self.controls_page(),
            Screen::Main => {
                let (mut rows, last) = self.rows(
                    77.0,
                    vec![
                        button(self.word(6136, "Autoplay"), None),
                        button(self.word(6115, "Start"), go(Screen::Start)),
                        button(self.word(6116, "Load game"), go(Screen::Load)),
                        button(self.word(6118, "Options"), go(Screen::Options)),
                        button(
                            self.word(6138, "Credits"),
                            go(Screen::Credits).filter(|_| self.credits.any()),
                        ),
                    ],
                );
                rows.push(Row {
                    kind: Kind::Button,
                    y: last,
                    text: self.word(6139, "Quit"),
                    act: go(Screen::Quit),
                    enabled: true,
                });
                let title = self.word(6135, "Main menu");
                Page { background: "Main", x: [62.0, 398.0], title, title_y: 77.0, rows, bar: None }
            }
            Screen::Start => {
                let (mut rows, level) = self.rows(
                    42.0,
                    vec![
                        button(self.word(6113, "Campaigns"), go(Screen::Campaigns)),
                        button(self.word(6114, "Single missions"), go(Screen::Singles)),
                        button(self.word(6137, "Multiplayer"), None),
                    ],
                );
                let at = self.settings.level.min(2);
                let words = ["Level : EASY", "Level : NORMAL", "Level : HARD"];
                rows.push(Row {
                    kind: Kind::Pick {
                        left: (at > 0).then_some(Act::Level(-1)),
                        right: (at < 2).then_some(Act::Level(1)),
                    },
                    y: level,
                    text: self.word(6256 + at as u32, words[at]),
                    act: None,
                    enabled: true,
                });
                let bar = Bar { y: level + GAP, left: back(Act::Go(Screen::Main)), right: Vec::new() };
                let title = self.word(6115, "Start");
                Page { background: "Main", x: [42.0, 488.0], title, title_y: 42.0, rows, bar: Some(bar) }
            }
            Screen::Campaigns => {
                let list = &self.missions.campaigns;
                let acts = (0..list.len())
                    .map(|c| self.missions.campaign_open(c).then_some(Act::Go(Screen::Missions(c))));
                let names = list.iter().map(|c| c.name.clone());
                let title = self.word(6113, "Campaigns");
                self.list("Main", title, names.zip(acts).collect(), Act::Go(Screen::Start))
            }
            Screen::Missions(c) => {
                let campaign = self.missions.campaigns.get(c);
                let name = campaign.map_or("", |c| c.name.as_str());
                let title = self.word(6144, "Campaign : %s").replace("%s", name);
                let missions = campaign.map_or(&[][..], |c| &c.missions);
                let rows = starts(missions).into_iter().enumerate();
                let rows = rows
                    .map(|(m, (name, act))| (name, act.filter(|_| self.missions.mission_open(c, m))))
                    .collect();
                self.list("Pl00", title, rows, Act::Go(Screen::Campaigns))
            }
            Screen::Singles => {
                let title = self.word(6114, "Single missions");
                self.list("Pl00", title, starts(&self.missions.singles), Act::Go(Screen::Start))
            }
            // The list control and the frame are the campaigns' (`0x10012dae`–`0x10012e6e`), the
            // background `ui/shell_ctrls.cfg`'s `load_game`.
            //
            // DEPARTURE: docs/43-shell.md#load-game -- the game's row is the save's name
            // alone; here its mission's comes after it ([`Slot::text`] as the program gives it).
            Screen::Load => {
                let row = |(n, slot): (usize, &Slot)| {
                    let text = if slot.text.is_empty() { EMPTY.to_owned() } else { slot.text.clone() };
                    (text, slot.filled.then_some(Act::Load(n)))
                };
                let rows = self.slots.iter().enumerate().map(row).collect();
                self.list("Pl00", self.word(6116, "Load game"), rows, Act::Go(Screen::Main))
            }
            Screen::Options => {
                let (rows, bar) = self.rows(
                    77.0,
                    vec![
                        button(self.word(6119, "Video"), go(Screen::Video)),
                        button(self.word(6120, "Audio"), go(Screen::Audio)),
                        button(
                            self.word(6121, "Customize controls"),
                            go(Screen::Controls).filter(|_| self.controls.open),
                        ),
                        button(self.word(6154, "Tune up controls"), None),
                    ],
                );
                let bar = Bar { y: bar, left: back(Act::Go(Screen::Main)), right: Vec::new() };
                let title = self.word(6118, "Options");
                Page { background: "Opts", x: [62.0, 398.0], title, title_y: 77.0, rows, bar: Some(bar) }
            }
            Screen::Video => video::page(self),
            Screen::Audio => {
                let volume = |text: String, value: u8, act: fn(i32) -> Act, y: f32| Row {
                    kind: Kind::Level {
                        share: f32::from(value) / 100.0,
                        left: (value > 0).then(|| act(-VOLUME_STEP)),
                        right: (value < 100).then(|| act(VOLUME_STEP)),
                    },
                    y,
                    text: format!("{text} : {value}%"),
                    act: None,
                    enabled: true,
                };
                let heard = self.heard;
                let rows = vec![
                    volume(self.word(6143, "SFX volume"), heard.sounds, Act::Sounds, 73.0),
                    volume(self.word(6142, "CD volume"), heard.music, Act::Music, 101.0),
                    Row {
                        kind: Kind::Check { on: heard.play_music },
                        y: 132.0,
                        text: self.word(6141, "Play CD tracks"),
                        act: Some(Act::PlayMusic),
                        enabled: true,
                    },
                ];
                let left = confirm(Act::KeepAudio, Act::DropAudio);
                let bar = Bar { y: 163.0, left, right: Vec::new() };
                let title = self.word(6140, "Audio options");
                Page { background: "Opts", x: [42.0, 590.0], title, title_y: 42.0, rows, bar: Some(bar) }
            }
            // Nothing but its background and the text (`0x10010c30`).
            Screen::Credits => Page {
                background: "Crdt",
                x: credits::SIDES,
                title: String::new(),
                title_y: 0.0,
                rows: Vec::new(),
                bar: None,
            },
            Screen::Quit => {
                let (rows, _) = self.rows(
                    163.0,
                    vec![
                        button(self.word(6152, "Yes"), Some(Act::Quit)),
                        button(self.word(6153, "No"), go(Screen::Main)),
                    ],
                );
                let title = self.word(6151, "Are you sure you want to quit?");
                Page { background: "Main", x: [92.0, 540.0], title, title_y: 163.0, rows, bar: None }
            }
        }
    }

    /// A list of names, as many as its frame has room for, those with no act greyed out, and the
    /// arrows that scroll it.
    fn list(
        &self,
        background: &'static str,
        title: String,
        all: Vec<(String, Option<Act>)>,
        back: Act,
    ) -> Page {
        let count = all.len();
        let first = self.first.min(count.saturating_sub(LIST_ROWS));
        let shown = all.into_iter().skip(first).take(LIST_ROWS);
        let (rows, bar) = self.rows(42.0, shown.map(|(t, act)| (Kind::Button, t, act)).collect());
        let bar = Bar {
            y: bar,
            left: vec![Icon { name: "back_button", act: Some(back) }],
            right: vec![
                Icon { name: "scroll_up_button", act: (first > 0).then_some(Act::Scroll(-1)) },
                Icon {
                    name: "scroll_down_button",
                    act: (first + LIST_ROWS < count).then_some(Act::Scroll(1)),
                },
            ],
        };
        Page { background, x: [42.0, 488.0], title, title_y: 42.0, rows, bar: Some(bar) }
    }

    /// The screen is going black: nothing more is taken.
    pub fn leaving(&self) -> bool {
        self.after.is_some()
    }

    fn set_focus(&mut self, focus: Option<Focus>) {
        let control = |f: Option<Focus>| match f {
            Some(Focus::Row(n, _)) => Some((0, n)),
            Some(Focus::Icon(right, n)) => Some((1 + usize::from(right), n)),
            None => None,
        };
        if control(focus) != control(self.focus) {
            self.since = self.now;
            if focus.is_some() {
                self.events.push(Event::Sound(SOUND_HILIGHT));
            }
        }
        self.focus = focus;
    }

    /// The cursor moved to a point of the page.
    pub fn cursor(&mut self, at: [f32; 2]) {
        if !self.leaving() && !self.asks_for_a_key() {
            let hit = self.page().hit(at);
            if hit != self.pressed {
                self.pressed = None;
            }
            self.set_focus(hit);
        }
    }

    /// The left button went down, or came up, at a point of the page. A control acts as the
    /// button goes down (`0x10016020`).
    pub fn button(&mut self, at: [f32; 2], down: bool) {
        self.pressed = None;
        if self.leaving() || !down {
            return;
        }
        if self.screen == Screen::Credits {
            return self.go(Screen::Main);
        }
        let hit = self.page().hit(at);
        self.set_focus(hit);
        if let Some(focus) = hit {
            self.press(focus);
        }
    }

    fn press(&mut self, focus: Focus) {
        let Some(act) = self.page().act(focus) else { return };
        self.pressed = Some(focus);
        self.next = self.now + SCROLL_MS;
        match &act {
            Act::PlayMusic
            | Act::Video(
                video::Set::Fullscreen | video::Set::Reflections | video::Set::Embm | video::Set::Subtitles,
            ) => {
                self.events.push(Event::Sound(SOUND_CHECK));
            }
            // An arrow clicks as what it moves has moved.
            Act::Sounds(_) | Act::Music(_) | Act::Level(_) => {}
            _ => self.events.push(Event::Sound(SOUND_CLICK)),
        }
        self.run(act);
    }

    pub fn key(&mut self, key: Key) {
        if self.leaving() || self.controls_key(key) {
            return;
        }
        // Esc and the space bar leave the credits, without a click (`0x10010538`).
        if self.screen == Screen::Credits {
            if matches!(key, Key::Escape | Key::Enter) {
                self.go(Screen::Main);
            }
            return;
        }
        let page = self.page();
        match key {
            Key::Up | Key::Down => {
                let all = page.controls();
                let here = self.focus.map(|f| match f {
                    Focus::Row(n, _) => Focus::Row(n, Part::Middle),
                    icon => icon,
                });
                let at = here.and_then(|h| all.iter().position(|&f| f == h));
                let next = match (at, key) {
                    (Some(n), Key::Down) => (n + 1) % all.len(),
                    (Some(n), _) => (n + all.len() - 1) % all.len(),
                    (None, Key::Down) => 0,
                    (None, _) => all.len().saturating_sub(1),
                };
                self.set_focus(all.get(next).copied());
            }
            Key::Left | Key::Right => {
                if let Some(Focus::Row(n, _)) = self.focus {
                    let part = if key == Key::Left { Part::Left } else { Part::Right };
                    if matches!(page.rows.get(n), Some(r) if matches!(r.kind, Kind::Pick { .. } | Kind::Level { .. }))
                    {
                        self.press(Focus::Row(n, part));
                        self.pressed = None;
                    }
                }
            }
            Key::Enter => {
                if let Some(focus) = self.focus {
                    self.press(focus);
                    self.pressed = None;
                    // A campaign opened by the key has its next mission under it, for another
                    // Enter to start: the mouse has its own place and is left to it.
                    if let (Screen::Missions(c), None) = (self.screen, self.focus)
                        && let Some(m) = self.missions.next_in(c)
                    {
                        self.first = m.saturating_sub(LIST_ROWS - 1);
                        self.focus = Some(Focus::Row(m - self.first, Part::Middle));
                        self.since = self.now;
                    }
                }
            }
            Key::Escape => {
                let act = match self.screen {
                    Screen::Main => Act::Go(Screen::Quit),
                    Screen::Quit => Act::Go(Screen::Main),
                    Screen::Audio => Act::DropAudio,
                    Screen::Controls => Act::Keys(controls::Do::Drop),
                    Screen::Video => Act::Video(video::Set::Drop),
                    Screen::Start | Screen::Options | Screen::Load | Screen::Credits => Act::Go(Screen::Main),
                    Screen::Campaigns | Screen::Singles => Act::Go(Screen::Start),
                    Screen::Missions(_) => Act::Go(Screen::Campaigns),
                };
                self.events.push(Event::Sound(SOUND_CLICK));
                self.run(act);
            }
        }
    }

    fn run(&mut self, act: Act) {
        let moved = |v: u8, by: i32| (i32::from(v) + by).clamp(0, 100) as u8;
        match act {
            Act::Go(screen) => self.go(screen),
            Act::Level(by) => {
                self.settings.level = (self.settings.level as i32 + by).clamp(0, 2) as usize;
                self.heard = self.settings;
                self.events.extend([Event::Keep(self.settings), Event::Sound(SOUND_CLICK)]);
            }
            // Each step clicks (`0x10018f29`), at the volume it has come to.
            Act::Sounds(by) => {
                self.heard.sounds = moved(self.heard.sounds, by);
                self.events.extend([Event::Hear(self.heard), Event::Sound(SOUND_CLICK)]);
            }
            Act::Music(by) => {
                self.heard.music = moved(self.heard.music, by);
                self.events.extend([Event::Hear(self.heard), Event::Sound(SOUND_CLICK)]);
            }
            Act::PlayMusic => {
                self.heard.play_music = !self.heard.play_music;
                self.events.push(Event::Hear(self.heard));
            }
            Act::KeepAudio => {
                self.settings = self.heard;
                self.events.push(Event::Keep(self.settings));
                self.go(Screen::Options);
            }
            Act::DropAudio => {
                self.events.push(Event::Hear(self.settings));
                self.go(Screen::Options);
            }
            Act::Video(set) => self.set_video(set),
            Act::Scroll(by) => {
                self.first = self.first.saturating_add_signed(by as isize);
            }
            Act::Keys(act) => self.run_controls(act),
            Act::Start(path) => self.leave(After::Start(path)),
            Act::Load(slot) => self.leave(After::Load(slot)),
            Act::Quit => self.leave(After::Quit),
        }
    }

    /// The screen goes black as it does for a mission, and to nothing: a picture of the wipe.
    pub fn close(&mut self) {
        self.leave(After::Quit);
    }

    /// The screen goes black to the sound it opened to (`0x10008e90`).
    fn leave(&mut self, after: After) {
        self.after = Some(after);
        self.wipe = self.wipe.closing();
        self.wiping = Some(self.now);
        self.events.push(Event::Sound(SOUND_START));
    }

    /// A frame at `now`: what has been asked for since the last.
    pub fn frame(&mut self, now: f64) -> Vec<Event> {
        self.now = now;
        if self.screen == Screen::Credits && !self.credits.frame(now) {
            self.go(Screen::Main);
        }
        // An arrow held down goes on moving its volume or its list.
        if let Some(focus) = self.pressed
            && now >= self.next
            && let Some(act @ (Act::Sounds(_) | Act::Music(_) | Act::Scroll(_))) = self.page().act(focus)
        {
            self.next = now + SCROLL_MS;
            self.run(act);
        }
        if let Some(start) = self.wiping
            && self.wipe.over(now - start)
        {
            // After a closing wipe the screen stays black until what it led to takes over.
            self.wiping = None;
            match self.after.as_ref() {
                Some(After::Start(path)) => self.events.push(Event::Start(path.clone())),
                Some(&After::Load(slot)) => self.events.push(Event::Load(slot)),
                Some(After::Quit) => self.events.push(Event::Quit),
                None => {}
            }
        }
        std::mem::take(&mut self.events)
    }

    /// The black over the screen now.
    pub fn patches(&self) -> Vec<wipe::Patch> {
        match (self.wiping, self.leaving()) {
            (Some(start), _) => self.wipe.patches(self.now - start),
            (None, true) => vec![([0.0, 0.0, 1.0, 1.0], [1.0; 4])],
            (None, false) => Vec::new(),
        }
    }

    /// Whether a focused control's lamps are in the dark half of their flash, of `interval` ms.
    fn dim(&self, interval: f64) -> bool {
        ((self.now - self.since) / interval).floor() as i64 % 2 != 0
    }

    /// Whether what flashes whatever is focused is lit.
    fn flash(&self, interval: f64) -> bool {
        (self.now / interval).floor() as i64 % 2 == 0
    }
}

/// The two icons of a page that sets something.
fn confirm(ok: Act, cancel: Act) -> Vec<Icon> {
    vec![Icon { name: "ok_button", act: Some(ok) }, Icon { name: "cancel_button", act: Some(cancel) }]
}

/// Rows that each start their mission.
fn starts(missions: &[missions::Mission]) -> Vec<(String, Option<Act>)> {
    missions.iter().map(|m| (m.name.clone(), Some(Act::Start(m.path.clone())))).collect()
}

#[cfg(test)]
mod tests;
