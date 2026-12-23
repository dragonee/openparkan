//! Saved games in the window (docs/17, "The engine's own saves"): the slots in the player's folder,
//! F7's among them, the game menu's save page, and a save played on from.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use parkan_formats::{note, userdir};
use parkan_world::briefing;
use parkan_world::cockpit::game_menu::{self, Asked};
use parkan_world::models;
use parkan_world::progress::{Say, Sender};
use parkan_world::save::{self, Head, Refused, Save};
use parkan_world::shell::Slot;
use parkan_world::shell::loading::Step;

use crate::{App, Args, audio, notice, scene};

/// The save page's six slots and the quick save's after them (docs/17, "`saveslots.cfg` and the
/// seven slots").
const SLOTS: usize = game_menu::SLOTS + 1;
const QUICK: usize = game_menu::SLOTS;
/// The game's folder of saves in its install, whose files are `slot1.sav` to `slot7.sav`.
const FOLDER: &str = "SAVE";
/// What F7 names its slot, string 6245, and has the message box say, 6246 (`0x100a50aa`,
/// `0x100a512c`).
const QUICK_SAVE: (u32, &str) = (6245, "Quick Save");
const GAME_SAVED: (u32, &str) = (6246, "Game saved...");

/// Where the slots' files are.
#[derive(Clone, Debug)]
pub struct Slots {
    dir: Option<PathBuf>,
}

impl Slots {
    /// In the player's own folder, whatever `--save-to-game` says: the game could not read one of
    /// these, and its own are in the install's.
    pub fn players() -> Slots {
        Slots { dir: userdir::resolve(FOLDER) }
    }

    #[cfg(test)]
    pub fn at(dir: PathBuf) -> Slots {
        Slots { dir: Some(dir) }
    }

    fn file(&self, slot: usize) -> Option<PathBuf> {
        self.dir.as_ref().map(|dir| dir.join(format!("slot{}.sav", slot + 1)))
    }

    /// What a slot's file says of itself; none for a slot with no file.
    fn head(&self, slot: usize) -> Option<Result<Head, Refused>> {
        self.file(slot).filter(|f| f.is_file()).map(|f| save::peek(&f))
    }

    /// The slots as the menus list them: the name the player gave each with its mission's, or why
    /// it is none to load.
    pub fn listed(&self, game: &Path) -> Vec<Slot> {
        let row = |slot| match self.head(slot) {
            None => Slot::default(),
            Some(Ok(head)) => {
                let mission = scene::mission_dir(game, &head.mission).map(|dir| briefing::title(&dir));
                let mission = mission.unwrap_or_default();
                Slot { text: format!("{} : {}", head.name, mission.trim()), filled: true }
            }
            Some(Err(why)) => Slot { text: why.to_string(), filled: false },
        };
        (0..SLOTS).map(row).collect()
    }

    /// The names the save page opens on.
    fn names(&self) -> [String; game_menu::SLOTS] {
        std::array::from_fn(|slot| self.head(slot).and_then(Result::ok).map(|h| h.name).unwrap_or_default())
    }

    pub fn read(&self, slot: usize) -> Result<Save, Refused> {
        match self.file(slot) {
            Some(file) => Save::read(&file),
            None => Err(Refused::Unread("the system names no folder to keep it in".to_owned())),
        }
    }

    /// The save `--load` names, by its file's number.
    pub fn numbered(&self, number: usize) -> Result<Save> {
        ensure!((1..=SLOTS).contains(&number), "--load: there are slots 1 to {SLOTS}");
        Ok(self.read(number - 1)?)
    }

    fn write(&self, slot: usize, app: &App, name: &str) -> Result<()> {
        let file = self.file(slot).context("the system names no folder to keep it in")?;
        let play = app.play.as_ref().context("there is no play to save")?;
        let said = app.hud.as_ref().map_or(&[][..], |h| h.cockpit.help.said());
        save::write(&file, play, said, &app.mission, name)?;
        note!("saved in slot {}, {:.0} s into it", slot + 1, play.hero.time_ms / 1000.0);
        Ok(())
    }
}

impl Args {
    /// These for the mission a save is laid over: at its level, with no briefing, and the hero left
    /// where the save has it.
    fn under_a_save(&self, head: &Head) -> Args {
        Args {
            level: head.level,
            skip_briefing: true,
            face: None,
            at: None,
            pod: None,
            drive: None,
            hq: false,
            take: None,
            build: None,
            capture: false,
            wingmen: false,
            tilde: false,
            outer: 0,
            zoom: false,
            ticks: 0,
            hold: Vec::new(),
            tap: Vec::new(),
            outcome: None,
            ..self.clone()
        }
    }
}

/// The play of the mission in `loaded` as `args` has it, or `save`'s, with nothing drawn of it yet.
pub fn open(
    game: &Path,
    loaded: &scene::Loaded,
    args: &Args,
    save: Option<&Save>,
) -> Result<Option<scene::Play>> {
    let Some(save) = save else { return scene::play(game, loaded, args, &mut |_| {}) };
    let fresh = scene::play(game, loaded, &args.under_a_save(&save.head), &mut |_| {})?;
    let (mut play, _) = save.resume(fresh.context("the mission has no hero")?)?;
    scene::set_up(&mut play, args);
    play.undraw();
    Ok(Some(play))
}

impl App {
    /// The mission the command line names, or the save it does.
    pub fn named(game: &Path, args: &Args) -> Result<App> {
        let Some(slot) = args.load else {
            let app = App::load(game, args, args.mission(), None, &mut |_| {});
            return app.with_context(|| notice::damaged(game));
        };
        App::resume(game, args, &Slots::players().numbered(slot)?, None, &mut |_| {})
    }

    /// The mission `save` was made in, loaded as [`App::load`] loads it, and the save laid over it.
    pub fn resume(
        game: &Path,
        args: &Args,
        save: &Save,
        audio: Option<audio::Audio>,
        tell: &mut dyn FnMut(Step),
    ) -> Result<App> {
        save.check(game)?;
        let mut app = App::load(game, &args.under_a_save(&save.head), &save.head.mission, audio, tell)?;
        let fresh = app.play.take().context("the mission has no hero")?;
        let (mut play, said) = save.resume(fresh)?;
        scene::set_up(&mut play, args);
        note!("taken up from a save of {}, {:.0} s into it", save.head.program, play.hero.time_ms / 1000.0);
        app.put(play)?;
        // What a restart starts with.
        app.args = Args { level: save.head.level, ..args.clone() };
        app.resumed = Some(said);
        Ok(app)
    }

    /// `play`, of the mission that is open, is played from now on in place of the one that was, and
    /// everything drawn is built from it: a unit made since the mission began is in none of what was.
    fn put(&mut self, mut play: scene::Play) -> Result<()> {
        let store = &mut self.world.store;
        let mut objects = models::build(&mut play.assembly, store, &self.loaded.mission)?;
        play.undraw();
        let view = scene::own_view(&mut objects, store, &play)?;
        play.draw_rounds(store, &mut objects)?;
        // What has been deleted, of what is drawn whole; a node by node one's nodes are hidden
        // as they are placed.
        for (instance, object) in objects.instances.iter_mut().zip(&objects.placed) {
            let target = play.battle.placed.iter().position(|p| p.object == *object);
            instance.hidden |= target.is_some_and(|t| play.deleted.get(t) == Some(&true));
        }
        self.world.objects = objects;
        self.view = Some(view);
        self.play = Some(play);
        Ok(())
    }

    /// The game's string, or the engine's own words for it.
    fn word(&self, (id, own): (u32, &str)) -> String {
        self.hud.as_ref().and_then(|h| h.cockpit.strings.get(&id)).map_or(own, String::as_str).to_owned()
    }

    /// The message box says `text`, from the system.
    pub fn say(&mut self, text: String) {
        if let Some(play) = self.play.as_mut() {
            play.says.push(Say::Text(Sender::System, text));
        }
    }

    /// F7: the play is saved into the seventh slot, and the message box says so, or why not.
    pub fn quick_save(&mut self) {
        if !self.play.as_ref().is_some_and(|p| p.may_save()) {
            return;
        }
        let said = match self.slots.write(QUICK, self, &self.word(QUICK_SAVE)) {
            Ok(()) => self.word(GAME_SAVED),
            Err(e) => {
                format!("{}: {}", game_menu::NOT_SAVED, notice::not_saved(&e))
            }
        };
        self.say(said);
    }

    /// F8: the quick save is asked for, which the program loads, whatever mission it is of. With no
    /// file there nothing happens (`0x100a51e0`), nor in the training campaign.
    pub fn quick_load(&mut self) {
        let training = self.play.as_ref().is_none_or(|p| p.training);
        self.wants = (!training && self.slots.head(QUICK).is_some()).then_some(QUICK);
    }

    /// The mission is left for the menus' *Load game* (exit code 3: the game menu's button, and L
    /// over a lost mission's panel).
    pub fn leave_to_load(&mut self) {
        self.to_load = true;
        self.leave = true;
    }

    /// *Save game*: the menu's save page.
    pub fn open_saves(&mut self) {
        if let Some(hud) = self.hud.as_mut() {
            hud.cockpit.saves = Some(game_menu::Page::new(self.slots.names()));
        }
    }

    /// What the save page asked for. A save goes back to the menu, which stays up, as its *Cancel*
    /// does (`0x10065781`).
    pub fn saves_asked(&mut self, asked: Asked) {
        if let Asked::Save(slot, name) = asked {
            if !self.play.as_ref().is_some_and(|p| p.may_save()) {
                return;
            }
            // DEPARTURE: docs/39-boarding.md#the-game-menu--read -- a slot never used is named
            // "empty", which a name typed into it starts with, and which it keeps if none is. Here
            // it opens blank, and a save given no name takes its mission's.
            let name =
                if name.is_empty() { briefing::title(&self.loaded.dir).trim().to_owned() } else { name };
            if let Err(e) = self.slots.write(slot, self, &name) {
                let why = notice::not_saved(&e);
                if let Some(page) = self.hud.as_mut().and_then(|h| h.cockpit.saves.as_mut()) {
                    page.failed = Some(why);
                }
                return;
            }
        }
        if let Some(hud) = self.hud.as_mut() {
            hud.cockpit.saves = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Slots;
    use crate::offscreen::{differing, frame, pictures, play_for, program};
    use crate::program::Program;
    use parkan_sim::effects::CueKind;
    use parkan_world::play::Mode;
    use parkan_world::shell::{Event, Screen};
    use std::collections::BTreeSet;
    use std::time::Duration;
    use winit::event::WindowEvent;

    const AWAY: Duration = Duration::from_millis(300);

    const C03_M02: &str = "--mission MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.02 --skip-briefing --level easy";

    /// What the window shows and names now.
    type Shown = ([Vec<u8>; 2], Vec<String>);

    fn shown(program: &mut Program) -> Shown {
        frame(program, 0);
        let app = program.app();
        // The objectives screen, the message box and the radar's ring are the cockpit's, on clocks of
        // their own, and no save's.
        let now = app.play.as_ref().unwrap().hero.time_ms;
        let cockpit = &mut app.hud.as_mut().unwrap().cockpit;
        cockpit.objectives.close();
        cockpit.messages = Default::default();
        cockpit.ring_since_ms = now;
        frame(program, 0);
        let app = program.app();
        (pictures(app), app.hud.as_ref().unwrap().cockpit.panels.names.clone())
    }

    fn press(program: &mut Program, scan: &'static str) {
        program.app().scan(scan, true);
        frame(program, 0);
        program.app().scan(scan, false);
    }

    /// F7, and F8 with as many frames drawn since the state was what it is: the snow falls by them.
    fn save(program: &mut Program) {
        press(program, "SCAN_F7");
    }

    fn load(program: &mut Program) {
        press(program, "SCAN_F8");
        frame(program, 0);
    }

    #[track_caller]
    fn alike(a: &Shown, b: &Shown, what: &str) {
        assert_eq!(a.1, b.1, "{what}: the names");
        assert_eq!([0, 1].map(|i| differing(&a.0[i], &b.0[i])), [0, 0], "{what}: pixels of the two pictures");
    }

    fn says(program: &mut Program) -> Option<String> {
        let box_ = &program.app().hud.as_ref().unwrap().cockpit.messages;
        box_.current().map(|(_, text)| text.to_owned())
    }

    /// F7 and F8 with units made in between: what is drawn and named after the load is what was as
    /// it was saved, and goes on as that did once the load's own changes are made to it too -- every
    /// clan's SuperAI built anew, as the game's load builds it (docs/15, "What else a SuperAI built
    /// anew starts from").
    #[test]
    #[ignore = "needs the game install"]
    fn a_quick_load_draws_the_world_as_it_was_saved_and_as_it_went_on() {
        let (mut program, own) = program("as-saved", C03_M02);
        play_for(&mut program, 20);
        save(&mut program);
        assert_eq!(says(&mut program).as_deref(), Some("Game saved..."));
        assert!(own.join("slot7.sav").is_file());
        if let Some(p) = program.app().play.as_mut().and_then(|p| p.progression.as_mut()) {
            p.built_anew();
        }
        let saved = shown(&mut program);
        play_for(&mut program, 25);
        let later = shown(&mut program);
        assert!(later.1.len() > saved.1.len(), "units were made after the save");
        load(&mut program);
        alike(&shown(&mut program), &saved, "as it was saved");
        play_for(&mut program, 25);
        alike(&shown(&mut program), &later, "as it went on");
        std::fs::remove_dir_all(&own).unwrap();
    }

    /// F8 works over a lost mission's panel, after a restart, and from another mission, whose save
    /// it is; F7 does nothing over the panel, and neither does anything in the training campaign or
    /// with no save there.
    #[test]
    #[ignore = "needs the game install"]
    fn the_quick_load_works_over_the_failed_panel_and_the_quick_save_does_not() {
        let (mut program, own) = program("failed", C03_M02);
        play_for(&mut program, 20);
        press(&mut program, "SCAN_F8");
        assert!(program.app().play.as_ref().unwrap().hero.time_ms > 0.0, "with no save it plays on");
        save(&mut program);
        let saved = shown(&mut program);
        let lose = |program: &mut Program| {
            let play = program.app().play.as_mut().unwrap();
            play.progression.as_mut().unwrap().progress.outcome = Some(false);
        };
        play_for(&mut program, 1);
        lose(&mut program);
        assert!(differing(&shown(&mut program).0[0], &saved.0[0]) > 10_000, "the panel is up");
        let written = || std::fs::metadata(own.join("slot7.sav")).unwrap().modified().unwrap();
        let before = written();
        press(&mut program, "SCAN_F7");
        assert_eq!(written(), before, "F7 does nothing on the panel");
        load(&mut program);
        alike(&shown(&mut program), &saved, "as it was saved");
        program.app().restart().unwrap();
        play_for(&mut program, 1);
        load(&mut program);
        alike(&shown(&mut program), &saved, "after a restart");

        let (mut other, others) =
            crate::offscreen::program("other", "--mission MISSIONS/Single.01 --skip-briefing");
        std::fs::create_dir_all(&others).unwrap();
        std::fs::copy(own.join("slot7.sav"), others.join("slot7.sav")).unwrap();
        load(&mut other);
        assert!(other.app().mission.ends_with("CAMPAIGN.03/Mission.02"));
        alike(&shown(&mut other), &saved, "from another mission");

        let training = "--mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.03 --skip-briefing";
        let (mut training, kept) = crate::offscreen::program("training", training);
        std::fs::create_dir_all(&kept).unwrap();
        press(&mut training, "SCAN_F7");
        assert!(!kept.join("slot7.sav").exists(), "the training campaign is not saved");
        std::fs::copy(own.join("slot7.sav"), kept.join("slot7.sav")).unwrap();
        press(&mut training, "SCAN_F8");
        assert!(training.app().mission.ends_with("CAMPAIGN.00/Mission.03"), "nor left by F8");
        for dir in [own, others, kept] {
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    /// A bot captured and boarded after the save is the neutral one it was, and its emblem its
    /// old clan's.
    #[test]
    #[ignore = "needs the game install"]
    fn a_quick_load_gives_a_captured_bot_back() {
        let (mut program, own) = program("captured", &format!("{C03_M02} --face 32_l_pl.dat,12"));
        play_for(&mut program, 1);
        save(&mut program);
        let saved = shown(&mut program);
        let enter = |program: &mut Program| {
            press(program, "SCAN_W_ENTER");
            play_for(program, 1);
        };
        enter(&mut program);
        let taken = shown(&mut program);
        assert!(differing(&taken.0[0], &saved.0[0]) > 0);
        enter(&mut program);
        assert!(matches!(program.app().play.as_ref().unwrap().mode(), Mode::Driving(_)), "aboard");
        load(&mut program);
        alike(&shown(&mut program), &saved, "as it was saved");
        enter(&mut program);
        alike(&shown(&mut program), &taken, "taken again");
        std::fs::remove_dir_all(&own).unwrap();
    }

    /// The loops playing as a save was made are started again, for the sounds of the play left
    /// behind have all stopped; and the ambient sounds do not wait for the time the player has
    /// gone back by.
    #[test]
    #[ignore = "needs the game install"]
    fn a_quick_load_is_heard() {
        let (mut program, own) = program("heard", C03_M02);
        // Which loops play once `ticks` have played, of those that did before.
        let hear = |program: &mut Program, ticks: usize, mut playing: BTreeSet<(u64, usize)>| {
            let play = program.app().play.as_mut().unwrap();
            for _ in 0..ticks {
                play.tick(crate::TICK_MS, [0.0; 2]);
                for cue in std::mem::take(&mut play.cues) {
                    match cue.kind {
                        CueKind::Loop => playing.insert(cue.key),
                        CueKind::Stop => playing.remove(&cue.key),
                        _ => false,
                    };
                }
            }
            playing
        };
        let playing = hear(&mut program, 600, BTreeSet::new());
        assert!(!playing.is_empty(), "the mission has loops");
        program.app().quick_save();
        let on = hear(&mut program, 1, playing);
        hear(&mut program, 600, BTreeSet::new());
        program.app().quick_load();
        let slot = program.app().wants.take().unwrap();
        program.quick_load(slot);
        assert_eq!(hear(&mut program, 1, BTreeSet::new()), on, "the loops that play");
        let now = program.app().play.as_ref().unwrap().hero.time_ms;
        assert!(
            program.app().ambience.as_mut().unwrap().frame(now, false).is_some(),
            "an ambient sound is due"
        );
        std::fs::remove_dir_all(&own).unwrap();
    }

    /// The whole way round: *Save game*, a slot, a name; *Load game*, which leaves for the menus'
    /// page; the slot's row, and the mission as it was saved. A damaged file is refused there, and
    /// in play by the message box, with the game going on.
    #[test]
    #[ignore = "needs the game install"]
    fn a_game_is_saved_by_the_game_menu_and_loaded_from_the_menus() {
        let (mut program, own) = program("pages", C03_M02);
        play_for(&mut program, 20);
        program.app().say("A line for the history.".to_owned());
        frame(&mut program, 0);
        let history =
            |program: &mut Program| program.app().hud.as_ref().unwrap().cockpit.help.said().to_vec();
        let said = history(&mut program);
        assert_eq!(said.last().unwrap().1, "A line for the history.");
        // No snow: its flakes fall by the frames drawn, and the menu has many.
        program.app().play.as_mut().unwrap().weather = None;
        let saved = shown(&mut program);
        let click = |program: &mut Program, at: [f32; 2]| {
            let app = program.app();
            let space = crate::hud_space(640, 480, &app.args);
            app.cursor = space.pixel(at, parkan_world::hud::Pin::CENTRE);
            program.mission_click();
        };
        press(&mut program, "SCAN_F3");
        assert_eq!(program.app().play.as_ref().unwrap().mode(), Mode::GameMenu);
        click(&mut program, [300.0, 240.0]);
        // The third slot, opened by a second click, and a name.
        for _ in 0..2 {
            click(&mut program, [300.0, 250.0]);
        }
        let page = |program: &mut Program| program.app().hud.as_mut().unwrap().cockpit.saves.clone();
        assert!(page(&mut program).unwrap().typing);
        for c in "raid1".chars() {
            program.app().hud.as_mut().unwrap().cockpit.saves.as_mut().unwrap().key(c);
        }
        // Esc is the page's, and does nothing on it; the menu under it stays up with it.
        let app = program.app();
        assert!(app.hud.as_mut().unwrap().cockpit.escape(app.play.as_mut().unwrap()));
        assert_eq!(page(&mut program).map(|p| p.names[2].clone()).as_deref(), Some("raid1"));
        frame(&mut program, 0);
        click(&mut program, [300.0, 370.0]);
        assert_eq!(page(&mut program), None, "back on the menu");
        assert_eq!(program.app().play.as_ref().unwrap().mode(), Mode::GameMenu);
        assert!(own.join("slot3.sav").is_file());

        // *Load game*: the menus, on their page.
        click(&mut program, [300.0, 270.0]);
        let menu = program.menu();
        assert_eq!(menu.shell.screen(), Screen::Load);
        let rows: Vec<(String, bool)> =
            menu.shell.page().rows.iter().map(|r| (r.text.clone(), r.enabled)).collect();
        assert_eq!(rows[2], ("raid1 : The Convoy".to_owned(), true));
        assert_eq!(rows[0], ("empty".to_owned(), false));
        assert_eq!(program.choose(Event::Load(2)).ok(), Some(()));
        assert_eq!(program.app().play.as_ref().unwrap().mode(), Mode::OnFoot);
        assert_eq!(history(&mut program), said, "the help screen's history with it");
        alike(&shown(&mut program), &saved, "as it was saved");

        // Nowhere to write: said, and the game goes on.
        let slots = std::mem::replace(&mut program.app().slots, Slots::at(own.join("slot3.sav")));
        press(&mut program, "SCAN_F7");
        let (what, why) =
            says(&mut program).unwrap().split_once(": ").map(|(a, b)| (a.to_owned(), b.to_owned())).unwrap();
        assert_eq!(what, super::game_menu::NOT_SAVED);
        press(&mut program, "SCAN_F3");
        click(&mut program, [300.0, 240.0]);
        click(&mut program, [300.0, 250.0]);
        click(&mut program, [300.0, 370.0]);
        assert_eq!(page(&mut program).unwrap().failed, Some(why.clone()), "the page stays up and says so");
        frame(&mut program, 0);
        click(&mut program, [300.0, 390.0]);
        press(&mut program, "SCAN_F3");
        let posted = crate::notice::posted().unwrap();
        assert!(posted.contains("A game you saved was not kept") && posted.contains(&why), "{posted}");
        program.app().slots = slots;

        // Cut short: refused on both ways in.
        for slot in ["slot3.sav", "slot7.sav"] {
            let whole = std::fs::read(own.join("slot3.sav")).unwrap();
            std::fs::write(own.join(slot), &whole[..whole.len().min(90_000)]).unwrap();
        }
        let clock = |program: &mut Program| program.app().play.as_ref().unwrap().hero.time_ms;
        let before = clock(&mut program);
        press(&mut program, "SCAN_F8");
        play_for(&mut program, 1);
        assert_eq!(says(&mut program).as_deref(), Some("The saved game is damaged."));
        assert!(clock(&mut program) > before, "and the game goes on");
        press(&mut program, "SCAN_F3");
        click(&mut program, [300.0, 270.0]);
        program.choose(Event::Load(2)).unwrap();
        assert_eq!(program.menu().shell.screen(), Screen::Load);
        assert!(crate::notice::posted().unwrap().contains("The saved game is damaged."));
        std::fs::remove_dir_all(&own).unwrap();
    }

    /// The save page lights a slot by the cursor alone: the one selected is drawn as any other until
    /// a second click opens it. And the caret of the slot open for typing holds still: its timer
    /// runs on the game's clock, which the menu stops (docs/39, "The game menu").
    #[test]
    #[ignore = "needs the game install"]
    fn the_save_pages_selected_slot_is_unmarked_and_its_caret_holds_still() {
        let (mut program, own) = program("slots", C03_M02);
        play_for(&mut program, 3);
        program.app().play.as_mut().unwrap().weather = None;
        let point = |program: &mut Program, at: [f32; 2]| {
            let app = program.app();
            let space = crate::hud_space(640, 480, &app.args);
            app.cursor = space.pixel(at, parkan_world::hud::Pin::CENTRE);
        };
        let click = |program: &mut Program, at: [f32; 2]| {
            point(program, at);
            program.mission_click();
        };
        // Between the slots and the buttons, on nothing.
        let away = [300.0, 340.0];
        press(&mut program, "SCAN_F3");
        click(&mut program, [300.0, 240.0]);
        point(&mut program, away);
        let none = shown(&mut program);
        click(&mut program, [300.0, 250.0]);
        point(&mut program, away);
        alike(&shown(&mut program), &none, "the third slot selected");
        click(&mut program, [300.0, 250.0]);
        point(&mut program, away);
        let open = shown(&mut program);
        assert!(differing(&open.0[0], &none.0[0]) > 0, "the slot opened is a field");
        for ms in [500, 1100] {
            std::thread::sleep(Duration::from_millis(ms));
            alike(&shown(&mut program), &open, &format!("{ms} ms on"));
        }
        // Nothing was saved, so the folder may not be there.
        let _ = std::fs::remove_dir_all(&own);
    }

    /// A mission stands still while its window is left, and that is the window's: a save made then
    /// is the mission as it stood, and one loaded then is shown, stands still in its turn, and goes
    /// on with nothing owed for the time away.
    #[test]
    #[ignore = "needs the game install"]
    fn a_save_and_a_load_in_a_window_that_is_left_leave_the_standing_still_to_it() {
        let (mut program, own) = program("left", C03_M02);
        play_for(&mut program, 5);
        let focus = |program: &mut Program, on: bool| {
            let event = WindowEvent::Focused(on);
            program.app().running.as_mut().unwrap().desk.hear(&event);
            program.mission_event(event).unwrap();
        };
        // The state in the file, between its head, which has the hour in it, and its checksum.
        let saved = |program: &mut Program| {
            program.app().quick_save();
            program.app().play.as_mut().unwrap().says.clear();
            let file = std::fs::read(own.join("slot7.sav")).unwrap();
            let head = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
            file[16 + head..file.len() - 32].to_vec()
        };
        let played = |program: &mut Program| program.app().play.as_ref().unwrap().hero.time_ms;
        program.app().running.as_mut().unwrap().desk.attend();
        frame(&mut program, 0);
        let (stood, time) = (saved(&mut program), played(&mut program));

        focus(&mut program, false);
        frame(&mut program, 4);
        assert!(program.app().away.is_some());
        assert!(saved(&mut program) == stood, "not a tick of it was played, nor is a pause in the file");
        focus(&mut program, true);
        play_for(&mut program, 2);
        assert!(played(&mut program) > time);

        // Loaded by a window that is left as it loads.
        focus(&mut program, false);
        program.quick_load(super::QUICK);
        let app = program.app();
        assert!(app.away.is_none() && app.view_proj.is_none());
        assert_eq!(played(&mut program), time, "the mission as it stood");
        frame(&mut program, 0);
        assert!(program.app().view_proj.is_some(), "it is shown");
        let shown = played(&mut program);
        frame(&mut program, 4);
        assert!(program.app().away.is_some(), "and stands still");
        program.app().owed = 0.0;
        std::thread::sleep(AWAY);
        focus(&mut program, true);
        program.mission_event(WindowEvent::RedrawRequested).unwrap();
        assert!(program.app().away.is_none());
        let owed = played(&mut program) - shown;
        assert!(owed < AWAY.as_secs_f64() * 1000.0 / 2.0, "{owed} ms played of the time away");
        frame(&mut program, 4);
        assert!(played(&mut program) > shown + owed, "and it goes on");
        std::fs::remove_dir_all(&own).unwrap();
    }
}
