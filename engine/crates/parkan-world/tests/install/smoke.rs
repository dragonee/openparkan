//! Every campaign mission and both single missions, played by a hand that never rests: it walks,
//! turns, fires, picks targets, takes and boards what stands by it, stands on the control pods,
//! opens the command views and clicks about in them, saves and loads. What it presses is drawn
//! from a seed, so a run that fails goes the same way again; a failure names its mission, its
//! seed and its tick.
//!
//! It says nothing of whether a mission can be won (`winnable.rs` does), only that nothing a
//! player does in the first minutes of one brings the engine down or takes a figure out of the
//! real numbers. `cargo test --test install smoke:: -- --ignored` runs these alone.

use crate::common::*;
use glam::{Mat4, Vec3};
use parkan_formats::{controls, gamedir};
use parkan_world::cockpit::Cockpit;
use parkan_world::cockpit::commander::Click;
use parkan_world::hud::{Pages, Pin, Space};
use parkan_world::keys::Keys;
use parkan_world::play::{Mode, Play, View};
use parkan_world::text::GameFont;
use std::collections::{BTreeMap, HashSet};

const TICK_MS: f64 = 1000.0 / 60.0;
/// Forty seconds of play, and two minutes in a release build, whose tick is ten times as quick.
const TICKS: usize = if cfg!(debug_assertions) { 2400 } else { 7200 };
/// The cockpit is drawn, and every figure looked at, once in this many ticks.
const LOOK: usize = 6;
/// The window the cockpit is laid out on.
const WINDOW: [f32; 2] = [1280.0, 720.0];

/// The keys of `hero.tbl` a hand leans on, forward twice as it is held the most.
const HELD: [&str; 10] = [
    "SCAN_W",
    "SCAN_W",
    "SCAN_S",
    "SCAN_A",
    "SCAN_D",
    "SCAN_LMOUSE",
    "SCAN_LMOUSE",
    "SCAN_R",
    "SCAN_F",
    "SCAN_LSHIFT",
];
/// The keys it taps: the guns, the devices, the picks, the cameras, the wingman menu, the take
/// and the board.
const TAPPED: [&str; 19] = [
    "SCAN_W_1",
    "SCAN_W_2",
    "SCAN_W_3",
    "SCAN_W_4",
    "SCAN_W_5",
    "SCAN_TAB",
    "SCAN_E",
    "SCAN_T",
    "SCAN_RMOUSE",
    "SCAN_W_ENTER",
    "SCAN_W_ENTER",
    "SCAN_Z",
    "SCAN_C",
    "SCAN_G",
    "SCAN_H",
    "SCAN_N",
    "SCAN_Y",
    "SCAN_TILDA",
    "SCAN_F3",
];
/// The keys that move a command view's camera.
const CAMERA: [&str; 6] =
    ["SCAN_G_LEFT", "SCAN_G_RIGHT", "SCAN_G_UP", "SCAN_G_DOWN", "SCAN_G_PGUP", "SCAN_G_PGDN"];

/// The hand on the keys, the mouse and the cockpit.
struct Hand {
    dice: u32,
    keys: Keys,
    held: HashSet<String>,
    mouse: [f32; 2],
    cursor: [f32; 2],
    /// The tick it thinks of something else to do, and the tick it goes somewhere else.
    next: usize,
    away: usize,
    /// How many times it has gone somewhere else.
    legs: usize,
    space: Space,
    cockpit: Cockpit,
    fonts: (GameFont, GameFont),
    save: Option<Play>,
    /// What it has done, by name, for the test to see that it did.
    did: BTreeMap<&'static str, usize>,
}

impl Hand {
    fn new(play: &Play, seed: u32) -> Hand {
        let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let keys = Keys::listed();
        let digit = |scan: &str| scan.trim_start_matches("SCAN_W_").parse::<usize>().is_ok();
        for scan in TAPPED.iter().chain(&CAMERA).filter(|s| !digit(s)) {
            assert!(keys.bound().any(|b| b.key == **scan), "{scan} is bound to nothing");
        }
        let pages = Pages::open(&game).unwrap();
        Hand {
            dice: seed,
            keys,
            held: HashSet::new(),
            mouse: [0.0; 2],
            cursor: WINDOW.map(|w| w / 2.0),
            next: 0,
            away: 0,
            legs: 0,
            space: Space::new(WINDOW[0], WINDOW[1]),
            cockpit: Cockpit::open(&game, &pages, play).unwrap(),
            fonts: (GameFont::ui(&game, "GAME_FONT").unwrap(), GameFont::ui(&game, "MENU_FONT").unwrap()),
            save: None,
            did: BTreeMap::new(),
        }
    }

    /// A number below `n`.
    fn roll(&mut self, n: usize) -> usize {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        (self.dice >> 4) as usize % n.max(1)
    }

    fn one_of<T: Copy>(&mut self, all: &[T]) -> Option<T> {
        let i = self.roll(all.len());
        all.get(i).copied()
    }

    fn count(&mut self, what: &'static str) {
        *self.did.entry(what).or_default() += 1;
    }

    fn view(&self, play: &Play) -> View {
        let eye = play.own_eye();
        let shift = self.held.contains("SCAN_LSHIFT");
        View { eye: eye.position, look: eye.forward, view_proj: first_person(&eye), shift }
    }

    /// A key down or up, to what the window hands it: a command view's camera, the wingman
    /// menu's digits, the unit the player drives, and then the command its chord binds.
    fn key(&mut self, play: &mut Play, scan: &str, down: bool) {
        if down && play.over() {
            return;
        }
        let view = play.view_mode().commands();
        let command = self.keys.command(scan, |m| self.held.contains(m), view).map(str::to_owned);
        let taken = view && command.as_ref().is_some_and(|c| play.command_key(c, down));
        let drives = matches!(play.mode(), Mode::OnFoot | Mode::Driving(_) | Mode::Manual(_));
        let digit = scan.strip_prefix("SCAN_W_").and_then(|d| d.parse().ok());
        if !taken {
            match digit {
                Some(n) if play.selector.state != parkan_sim::orders::State::Off => {
                    if down {
                        play.wingman_digit(n);
                    }
                }
                _ if drives => play.key(scan, down),
                _ => {}
            }
        }
        if !down {
            self.held.remove(scan);
            return;
        }
        self.held.insert(scan.to_owned());
        match command.as_deref() {
            _ if taken => {}
            Some(controls::CMD_GAME_MENU) => {
                play.game_menu();
            }
            Some(controls::CMD_JAMES_SATELLITE_MAP) => self.cockpit.map.toggle(),
            Some(c) if drives => {
                let view = self.view(play);
                play.command(c, &view);
            }
            _ => {}
        }
    }

    /// Esc: back a mode, out of the bot, the view, the screen or the menu.
    fn escape(&mut self, play: &mut Play) {
        if self.cockpit.designer.is_open() {
            self.cockpit.designer.escape();
        } else if play.mode() != Mode::OnFoot && play.roll_back() {
            self.count("escaped");
        }
    }

    /// Somewhere else on the map, where there is something to do: 12 m from a unit it takes or
    /// boards with Enter, further off from one it means to fight, or on a building's control pod,
    /// where it stands until the building is taken and opens what it has. The walk there is the
    /// one thing a hand of two minutes has no time for.
    fn go(&mut self, play: &mut Play, tick: usize) {
        while play.mode() != Mode::OnFoot {
            if !play.roll_back() {
                return;
            }
        }
        if play.hero.dead() || play.over() {
            return;
        }
        self.let_go(play);
        let alive = |t: &usize| play.battle.combat.targets[*t].alive && !play.deleted[*t];
        let mine = |t: &usize| play.units[*t].clan == Some(play.player_clan);
        let units: Vec<usize> = play.robots.iter().map(|(t, _)| *t).filter(alive).collect();
        let (own, others): (Vec<usize>, Vec<usize>) = units
            .iter()
            .partition(|t| mine(t) || play.units[**t].clan.is_some_and(|c| !play.thinks(Some(c))));
        let pods: Vec<usize> = play.buildings.iter().map(|b| b.target).filter(alive).collect();
        let held: Vec<usize> = pods.iter().copied().filter(mine).collect();
        // Each in its turn, so that a short run has had them all.
        let (all, what) = [(own, 0), (held, 1), (others, 2), (pods, 1)][self.legs % 4].clone();
        self.legs += 1;
        let Some(t) = self.one_of(&all) else { return };
        let around = self.roll(628) as f32 / 100.0;
        match what {
            0 if play.stand_facing(t, 12.0, around) => {
                self.count("stood by a unit to take");
                play.tick(TICK_MS, [0.0; 2]);
                for _ in 0..=play.targets.listed.len() {
                    if play.targets.current == Some(t) {
                        break;
                    }
                    play.targets.select_next();
                }
                // It takes one that is neutral and boards a large one; from an HQ's seat it opens
                // the HQ's view.
                for _ in 0..2 {
                    self.key(play, "SCAN_W_ENTER", true);
                    self.key(play, "SCAN_W_ENTER", false);
                }
                if matches!(play.mode(), Mode::Driving(_) | Mode::HqCommand(_)) {
                    self.count("boarded a unit");
                }
                if play.units[t].clan == Some(play.player_clan) {
                    self.count("had a unit of its own by it");
                }
            }
            1 if play.stand_on_pod(t) => {
                self.count("stood on a pod");
                // The pod sinks into place and its glass closes before the building is taken.
                self.next = tick + 540;
                self.away = tick + 1500;
            }
            2 => {
                let distance = [25.0, 40.0, 80.0, 120.0][self.roll(4)];
                if play.stand_facing(t, distance, around) {
                    self.count("stood before an enemy");
                }
            }
            _ => {}
        }
    }

    /// Every key held comes up.
    fn let_go(&mut self, play: &mut Play) {
        let mut held: Vec<String> = self.held.iter().cloned().collect();
        held.sort();
        for scan in held {
            self.key(play, &scan, false);
        }
        self.mouse = [0.0; 2];
    }

    /// A click in a command view or on a building's screen: the panel under the cursor takes it,
    /// or the world.
    fn click(&mut self, play: &mut Play) {
        let now = play.hero.time_ms;
        let (left, right) =
            (self.space.layout(self.cursor, Pin::TOP_LEFT), self.space.layout(self.cursor, Pin::TOP_RIGHT));
        let cockpit = &mut self.cockpit;
        if cockpit.designer.takes_input(play) {
            let at = parkan_world::cockpit::designer::layout_point(self.space, self.cursor);
            cockpit.designer.click(play, at, &cockpit.strings);
            return;
        }
        if play.commander.ghost.is_some() {
            play.commit_placement();
            return;
        }
        let eye = play.eye();
        let pick = play.pick(parkan_world::pick::ray(first_person(&eye), eye.position, self.cursor, WINDOW));
        match cockpit.commander.click(play, &mut cockpit.map, left, right, now) {
            Click::Factory(t, parkan_world::cockpit::factory::Click::Constructor) => {
                cockpit.designer.open(play, t, &cockpit.strings).expect("the designer opens");
                self.count("opened the designer");
            }
            Click::Factory(t, click) => play.factory_click(t, click),
            Click::Pick(act) => {
                if play.open_pick(act) && !cockpit.map.open {
                    cockpit.map.toggle();
                }
                self.count("gave an order with a target");
            }
            Click::Taken => self.count("clicked the panel"),
            Click::World => {
                if let Some((page, always)) = play.click_world(pick)
                    && (always || cockpit.commander.page != 0)
                {
                    cockpit.commander.turn(play, page, now);
                }
                self.count("clicked the world");
            }
        }
    }

    /// What the hand does for the next while in a command view or on a screen.
    fn command(&mut self, play: &mut Play) {
        // Anywhere over the world, on the panel at the top left, or down its column of buttons.
        let (over, panel) = (self.roll(3), [(WINDOW[0], WINDOW[1]), (400.0, 200.0), (40.0, 400.0)]);
        let (w, h) = panel[over];
        let at = [self.roll(w as usize) as f32, self.roll(h as usize) as f32];
        self.cursor = if over == 0 { at } else { self.space.pixel(at, Pin::TOP_LEFT) };
        match self.roll(24) {
            0 => {
                let undo = play.right_click(self.cockpit.commander.page, self.cockpit.map.open);
                if undo.page_zero {
                    self.cockpit.commander.page = 0;
                }
                if undo.close_map {
                    self.cockpit.map.toggle();
                }
            }
            1..=4 if play.mode().commands() => {
                // Every unit of the player's, and a row of their order menu.
                let units = play.own_units_within(u32::MAX);
                let some: Vec<usize> = units.into_iter().filter(|_| self.roll(3) > 0).collect();
                play.commander.units = some;
                let rows = play.hq_rows();
                if let Some(row) = self.one_of(&rows)
                    && let Some(act) = play.hq_command(row)
                {
                    play.open_pick(act);
                    self.count("gave an order");
                }
            }
            5 if play.mode().commands() => {
                let units = play.own_units_within(u32::MAX);
                if let Some(t) = self.one_of(&units) {
                    let level = self.roll(3) as u8;
                    if play.telepresence(t, level) {
                        self.count("took a unit over");
                    }
                }
            }
            6..=8 if play.mode().commands() => {
                let page = self.roll(9) as u8;
                let now = play.hero.time_ms;
                self.cockpit.commander.turn(play, page, now);
            }
            9 | 10 => {
                let rows = play.research_rows();
                if let Some(item) = self.one_of(&rows) {
                    play.order_research(item);
                }
            }
            11 | 12 => {
                let mine: Vec<usize> = play
                    .factories
                    .iter()
                    .map(|f| f.target)
                    .filter(|&t| play.units[t].clan == Some(play.player_clan))
                    .collect();
                if let Some(t) = self.one_of(&mine) {
                    play.factory_click(t, parkan_world::cockpit::factory::Click::Build);
                }
            }
            13 => self.escape(play),
            14 | 15 => {
                self.let_go(play);
                let scan = self.one_of(&CAMERA).expect("not empty");
                self.key(play, scan, true);
            }
            _ => self.click(play),
        }
        self.next += 6 + self.roll(30);
    }

    /// What it does for the next while with a unit in hand.
    fn drive(&mut self, play: &mut Play) {
        self.let_go(play);
        for _ in 0..1 + self.roll(3) {
            let scan = self.one_of(&HELD).expect("not empty");
            self.key(play, scan, true);
        }
        if self.roll(2) == 0 {
            let scan = self.one_of(&TAPPED).expect("not empty");
            let on_foot = play.mode() == Mode::OnFoot;
            self.key(play, scan, true);
            self.key(play, scan, false);
            if on_foot && matches!(play.mode(), Mode::Driving(_)) {
                self.count("boarded a unit");
            }
        }
        self.mouse = [self.roll(41) as f32 - 20.0, self.roll(21) as f32 - 10.0];
        if self.roll(3) == 0 {
            self.mouse = [0.0; 2];
        }
        if play.mode() != Mode::OnFoot && self.roll(12) == 0 {
            self.escape(play);
        }
        self.next += 10 + self.roll(110);
    }

    /// The hand's part of tick `tick`.
    fn act(&mut self, play: &mut Play, tick: usize) {
        if tick >= self.away {
            self.next = tick;
            self.away = tick + 600 + self.roll(600);
            self.go(play, tick);
        }
        if tick < self.next {
            return;
        }
        self.next = tick;
        // The quick save and load, once in a while; the training campaign refuses both.
        match self.roll(60) {
            0 if play.may_save() => {
                self.save = Some(play.clone());
                self.count("saved");
            }
            1 => {
                if let Some(save) = &self.save {
                    // The window names what was made since, and lets every key go.
                    *play = save.clone().resumed();
                    self.held.clear();
                    self.count("loaded");
                }
            }
            _ => {}
        }
        match play.mode() {
            Mode::GameMenu => {
                play.game_menu();
                self.next += 10;
            }
            Mode::OnFoot | Mode::Driving(_) | Mode::Manual(_) => self.drive(play),
            Mode::HqCommand(_) | Mode::Command(_) | Mode::Factory(_) => {
                self.count(if play.mode().commands() { "opened a command view" } else { "opened a screen" });
                self.command(play);
            }
        }
    }

    /// What the window draws of the play, less the graphics card: the cockpit, the effects'
    /// sprites and the lights, every place of theirs a number.
    fn draw(&mut self, play: &mut Play) {
        let now = play.hero.time_ms;
        if !play.mode().shows_cursor() && self.cockpit.designer.is_open() {
            self.cockpit.designer.close();
        }
        // A quick load may have taken units away that were named, and a factory made others.
        self.cockpit.panels.names.truncate(play.names.len());
        for t in self.cockpit.panels.names.len()..play.names.len() {
            let name = parkan_world::cockpit::panels::target_name(play, t, &self.cockpit.strings);
            self.cockpit.panels.names.push(name);
        }
        play.added.clear();
        let eye = play.eye();
        finite("the eye", eye.position);
        finite("the eye's way", eye.forward);
        finite("the eye's top", eye.up);
        let view_proj = first_person(&eye);
        self.cockpit.update(play, now);
        let drawn = self.cockpit.draw(play, self.space, &self.fonts.0, &self.fonts.1, view_proj);
        for v in drawn.batches.iter().flat_map(|b| &b.vertices) {
            assert!(v.position.iter().chain(&v.colour).all(|x| x.is_finite()), "the cockpit draws at {v:?}");
        }
        for (_, sprite) in play.sprites_through(eye.position, view_proj) {
            finite(&sprite.material, sprite.centre);
            assert!(sprite.width.is_finite() && sprite.height.is_finite(), "{sprite:?}");
        }
        play.vertex_lights();
        play.light_discs(eye.position, view_proj);
    }
}

/// The eye's matrix on [`WINDOW`], as the window has it.
fn first_person(eye: &parkan_world::robot::Eye) -> Mat4 {
    let aspect = WINDOW[0] / WINDOW[1];
    let fov_y = 2.0 * ((eye.fov_x / 2.0).tan() / aspect).atan();
    let view = Mat4::look_to_rh(eye.position, eye.forward, eye.up);
    Mat4::perspective_infinite_reverse_rh(fov_y, aspect, eye.near) * view
}

fn finite(what: &str, v: Vec3) {
    assert!(v.is_finite(), "{what} is at {v}");
}

/// What is wrong on any tick of any mission, whatever was pressed.
fn sound(play: &Play) {
    let targets = &play.battle.combat.targets;
    assert!(
        [play.units.len(), play.names.len(), play.deleted.len(), play.battle.objects.len()]
            .iter()
            .all(|&n| n == targets.len()),
        "every target has its unit, its name and its object"
    );
    let (lo, hi) = play.ground.world_box();
    let body = |what: &str, r: &parkan_world::robot::Robot, stands: bool| {
        let b = &r.walker.body;
        finite(what, b.position);
        finite(what, Vec3::from_array(b.velocity));
        finite(what, Vec3::from_array(b.spin));
        assert!(b.yaw.is_finite(), "{what} heads {}", b.yaw);
        // The map's edge holds every machine in.
        let p = b.position;
        assert!(
            !stands || (p.x >= lo.x - 1.0 && p.y >= lo.y - 1.0 && p.x <= hi.x + 1.0 && p.y <= hi.y + 1.0),
            "{what} is off the map, at {p}"
        );
        assert!(!stands || p.z > lo.z - 100.0, "{what} has fallen through the ground, to {p}");
    };
    body("the hero", &play.hero.robot, !play.hero.dead());
    for (t, r) in play.robots.iter().chain(&play.emplacements) {
        let alive = targets[*t].alive && !play.deleted[*t];
        body(&format!("{} ({t})", play.names[*t]), r, alive);
        assert!(play.battery(Some(*t)).is_none_or(f32::is_finite), "{}'s battery", play.names[*t]);
    }
    for (t, target) in targets.iter().enumerate() {
        finite(&play.names[t], target.position);
        finite(&play.names[t], target.centre);
        for n in target.parts.iter().filter_map(|p| p.life.as_ref()).flat_map(|l| &l.nodes) {
            // A node's maximum is its life's ceiling, and a repair's and a dock's.
            assert!(
                n.life.is_finite() && n.max.is_finite() && n.life <= n.max * 1.001 + 0.01,
                "{} ({t}) has a node at {} of {}",
                play.names[t],
                n.life,
                n.max
            );
        }
    }
    for l in play.hero.lives.iter().flatten() {
        assert!(l.nodes.iter().all(|n| n.life.is_finite()), "the hero's life");
    }
    for r in &play.battle.combat.rounds {
        finite("a round", r.position);
        finite("a round", r.velocity);
        assert!(r.life.is_finite() && r.remaining.is_finite(), "{r:?}");
    }
    for (owner, i) in &play.fx.instances {
        assert!(i.frame.origin.is_finite(), "{owner:?}'s {} is at {}", i.effect.name, i.frame.origin);
    }
    for cue in &play.cues {
        assert!(cue.position.is_finite(), "{cue:?}");
    }
    // Nothing is left behind for good: rounds end with their range, and an effect with its time.
    assert!(play.battle.combat.rounds.len() < 2000, "{} rounds in the air", play.battle.combat.rounds.len());
    assert!(play.fx.instances.len() < 20_000, "{} effects", play.fx.instances.len());
}

/// Names the mission, the seed and the tick of whatever fails under it.
struct Where {
    mission: &'static str,
    seed: u32,
    tick: usize,
    did: String,
}

impl Drop for Where {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let Where { mission, seed, tick, did } = self;
            eprintln!(
                "{mission}, seed {seed}: failed on tick {tick}, {:.1} s in, {did}",
                *tick as f64 / 60.0
            );
        }
    }
}

/// Play `mission` for [`TICKS`] with a hand of `seed`, the hero in god mode when `god`: what the
/// hand did.
fn rough(mission: &'static str, seed: u32, god: bool) -> BTreeMap<&'static str, usize> {
    let mut at = Where { mission, seed, tick: 0, did: "loading".into() };
    let mut play = campaign_play(mission);
    // The engine's own keys, whatever the install or the player has made of them.
    play.set_keys(Keys::listed()).unwrap();
    let dir = gamedir::resolve(&play.assembly.game, mission).unwrap();
    play.load_weather(&dir);
    if god {
        play.god_mode();
    }
    let mut hand = Hand::new(&play, seed);
    for tick in 0..TICKS {
        (at.tick, at.did) = (tick, format!("in {:?} with {:?} held", play.mode(), hand.held));
        hand.act(&mut play, tick);
        play.update_input();
        play.command_frame(play.hero.time_ms / 1000.0, parkan_world::command::Edges::default());
        play.tick(TICK_MS, hand.mouse);
        if tick % LOOK == 0 {
            sound(&play);
            hand.draw(&mut play);
            play.cues.clear();
            play.says.clear();
        }
    }
    // What the scripts called that the engine does not answer (`Answers::call`): a mission that
    // asks for something new shows here, and not only in what does not happen.
    let unanswered = &play.progression.as_ref().unwrap().unanswered;
    assert!(
        unanswered.iter().all(|f| [16, 17, 18, 40, 58, 65].contains(f)),
        "functions {unanswered:?} go unanswered"
    );
    hand.did
}

/// Each mission twice: with a hero nothing kills, so that the play goes on, and with one that is
/// lost, as a player's is.
fn played(mission: &'static str) {
    for (seed, god) in [(0x2026, true), (0x1213, false)] {
        let did = rough(mission, seed, god);
        println!("{mission}, seed {seed}: {did:?}");
    }
}

macro_rules! missions {
    ($($name:ident: $path:literal,)*) => {
        const PLAYED: &[&str] = &[$($path),*];
        $(
            #[test]
            #[ignore = "needs the game install"]
            fn $name() {
                played($path);
            }
        )*
    };
}

missions! {
    c00_m01_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01",
    c00_m02_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.02",
    c00_m03_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.03",
    c00_m04_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.04",
    c01_m01_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.01",
    c01_m02_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.02",
    c01_m03_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.03",
    c01_m04_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.04",
    c02_m01_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.02/Mission.01",
    c02_m02_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.02/Mission.02",
    c02_m03_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.02/Mission.03",
    c02_m04_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.02/Mission.04",
    c03_m01_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.01",
    c03_m02_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.02",
    c03_m03_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.03",
    c03_m04_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.04",
    c04_m01_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.04/Mission.01",
    c04_m02_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.04/Mission.02",
    c05_m01_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.05/Mission.01",
    c05_m02_is_played_roughly: "MISSIONS/CAMPAIGN/CAMPAIGN.05/Mission.02",
    single_01_is_played_roughly: "MISSIONS/Single.01",
    single_02_is_played_roughly: "MISSIONS/Single.02",
}

/// The list above is the install's own: every campaign's missions and every single one.
#[test]
#[ignore = "needs the game install"]
fn no_mission_of_single_play_is_left_out() {
    let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
    let within = |dir: &str, start: &str| {
        let mut names: Vec<String> = std::fs::read_dir(gamedir::resolve(&game, dir).unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .filter(|n| n.to_ascii_lowercase().starts_with(start))
            .map(|n| format!("{dir}/{n}"))
            .collect();
        names.sort();
        names
    };
    let mut there: Vec<String> =
        within("MISSIONS/CAMPAIGN", "campaign.").iter().flat_map(|c| within(c, "mission.")).collect();
    there.extend(within("MISSIONS", "single."));
    let there: Vec<String> = there.iter().map(|p| p.to_ascii_lowercase()).collect();
    let played: Vec<String> = PLAYED.iter().map(|p| p.to_ascii_lowercase()).collect();
    assert_eq!(there, played);
}

/// And the check itself finds what it looks for: a figure that is no number, a life over its most
/// and a machine off the map, each put there by hand.
#[test]
#[ignore = "needs the game install"]
fn the_check_finds_what_is_put_wrong_by_hand() {
    let spoil: [fn(&mut Play); 4] = [
        |play| play.robots[0].1.walker.body.position.x = f32::NAN,
        |play| play.hero.robot.walker.body.velocity[1] = f32::INFINITY,
        |play| {
            let life = play.battle.combat.targets[0].parts[0].life.as_mut().unwrap();
            life.nodes[0].life = life.nodes[0].max * 2.0;
        },
        |play| play.robots[0].1.walker.body.position.y = -500.0,
    ];
    for (i, spoil) in spoil.into_iter().enumerate() {
        let mut play = campaign_play(gamedir::MISSION_01);
        play.tick(TICK_MS, [0.0; 2]);
        sound(&play);
        spoil(&mut play);
        let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sound(&play)));
        assert!(found.is_err(), "number {i} goes unseen");
    }
}
