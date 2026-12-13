//! The quick save and the quick load in the window (docs/14, "Quick save and quick load"), and
//! a play put in place of the one being played.

use anyhow::Result;
use parkan_formats::fault;
use parkan_world::models;

use crate::{App, GAME_SAVED, GAME_SAVED_TEXT, ambience, cd_player, open_audio, scene, theme};

/// A quick save: the play and its cockpit, as they stood when F7 was pressed
/// ([`parkan_world::play::Play::quick_save`]). What draws them is built again as they are loaded.
pub struct QuickSave {
    play: scene::Play,
    cockpit: Option<parkan_world::cockpit::Cockpit>,
}

impl App {
    /// F7: the play is kept, and the message box says string 6246, "Game saved...".
    pub fn quick_save(&mut self) {
        let Some(play) = self.play.as_mut() else { return };
        let cockpit = self.hud.as_ref().map(|h| h.cockpit.clone());
        let saved = self.hud.as_ref().and_then(|h| h.cockpit.strings.get(&GAME_SAVED).cloned());
        if let Some(play) = play.quick_save(saved.as_deref().unwrap_or(GAME_SAVED_TEXT)) {
            self.quick = Some(QuickSave { play, cockpit });
        }
    }

    /// F8: the quick save is played on from, and with none nothing happens.
    pub fn quick_load(&mut self) {
        let Some(save) = self.quick.as_ref() else { return };
        let Some(play) = scene::Play::quick_load(&save.play) else { return };
        let cockpit = save.cockpit.clone();
        if let Err(e) = self.put(play) {
            return fault!("cannot load the quick save: {e:#}");
        }
        if let (Some(hud), Some(cockpit)) = (self.hud.as_mut(), cockpit) {
            hud.cockpit = cockpit;
        }
    }

    /// `play`, of the mission that is open, is played from now on in place of the one that was.
    /// Everything drawn is built from it, whatever its drawing was made with: a restart has
    /// other textures than the play before it had, and a unit made since `play` stood so is in
    /// none of it.
    fn put(&mut self, mut play: scene::Play) -> Result<()> {
        let store = &mut self.world.store;
        let mut objects = models::build(&mut play.assembly, store, &self.loaded.mission)?;
        play.undraw();
        let view = scene::own_view(&mut objects, store, &play)?;
        play.draw_rounds(store, &mut objects)?;
        // What has been deleted, of what is drawn whole; a node by node one's nodes are hidden
        // as they are placed.
        for (instance, object) in objects.instances.iter_mut().zip(&objects.placed) {
            let target = play.battle.objects.iter().position(|o| o == object);
            instance.hidden |= target.is_some_and(|t| play.deleted.get(t) == Some(&true));
        }
        self.world.objects = objects;
        self.view = Some(view);
        if let Some(r) = self.running.as_mut() {
            let (d, q) = (&r.gpu.device, &r.gpu.queue);
            let w = &self.world;
            r.renderer.set_world(d, q, &w.store.textures, Some(&w.terrain), Some(&w.objects));
            r.renderer.set_sprite_looks(d, &scene::sprite_looks(&play));
            // The outcome's panel goes with the outcome.
            scene::clear_briefing(&mut r.renderer, d, q);
        }
        // Every sound of the play left behind stops, and the theme, the music and the ambient
        // sounds start as a mission's do: the game runs again from its start to load.
        self.audio = open_audio(&self.game, &self.args);
        theme(&mut self.audio, &self.game, &self.loaded);
        self.cd = Some(cd_player(&self.game));
        self.ambience = ambience(&self.game, &self.loaded);
        self.play = Some(play);
        self.scans.clear();
        self.held.clear();
        self.left_down = None;
        self.last_mode = None;
        self.owed = 0.0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::offscreen::{app, differing, frame, pictures, play_for};
    use parkan_sim::effects::CueKind;
    use std::collections::BTreeSet;

    const C03_M02: &str = "--mission MISSIONS/CAMPAIGN/CAMPAIGN.03/Mission.02 --skip-briefing --level easy";

    /// What the window shows and names now.
    fn shown(app: &mut App) -> ([Vec<u8>; 2], Vec<String>) {
        frame(app, 0);
        (pictures(app), app.hud.as_ref().unwrap().cockpit.panels.names.clone())
    }

    /// F7, without the line it has the message box say.
    fn save(app: &mut App) {
        app.quick_save();
        assert!(app.quick.is_some());
        app.play.as_mut().unwrap().says.clear();
    }

    #[track_caller]
    fn alike(a: &([Vec<u8>; 2], Vec<String>), b: &([Vec<u8>; 2], Vec<String>), what: &str) {
        assert_eq!(a.1, b.1, "{what}: the names");
        assert_eq!([0, 1].map(|i| differing(&a.0[i], &b.0[i])), [0, 0], "{what}: pixels of the two pictures");
    }

    /// What is drawn and named after a load is what was as it was saved, and goes on as that did.
    #[test]
    #[ignore = "needs the game install"]
    fn a_quick_load_draws_the_world_as_it_was_saved_and_as_it_went_on() {
        let mut app = app(C03_M02);
        play_for(&mut app, 20);
        save(&mut app);
        let saved = shown(&mut app);
        play_for(&mut app, 25);
        let later = shown(&mut app);
        assert!(later.1.len() > saved.1.len(), "units were made after the save");
        app.quick_load();
        alike(&shown(&mut app), &saved, "as it was saved");
        play_for(&mut app, 25);
        alike(&shown(&mut app), &later, "as it went on");
    }

    /// F8 works over a lost mission's panel, and takes the panel away with the loss.
    #[test]
    #[ignore = "needs the game install"]
    fn a_quick_load_takes_the_failed_panel_away() {
        let mut app = app(C03_M02);
        play_for(&mut app, 1);
        save(&mut app);
        let saved = shown(&mut app);
        app.play.as_mut().unwrap().progression.as_mut().unwrap().progress.outcome = Some(false);
        let lost = shown(&mut app);
        assert!(differing(&lost.0[0], &saved.0[0]) > 10_000, "the panel is up");
        app.quick_load();
        alike(&shown(&mut app), &saved, "as it was saved");
    }

    /// A save outlives a restart, which has the mission's textures loaded again in an order of
    /// its own.
    #[test]
    #[ignore = "needs the game install"]
    fn a_quick_save_is_loaded_after_a_restart() {
        let mut app = app(C03_M02);
        play_for(&mut app, 20);
        save(&mut app);
        let saved = shown(&mut app);
        app.restart().unwrap();
        play_for(&mut app, 1);
        app.quick_load();
        alike(&shown(&mut app), &saved, "as it was saved");
    }

    /// A bot captured and boarded after the save is the neutral one it was, and its emblem its
    /// old clan's.
    #[test]
    #[ignore = "needs the game install"]
    fn a_quick_load_gives_a_captured_bot_back() {
        let mut app = app(&format!("{C03_M02} --face 32_l_pl.dat,12"));
        play_for(&mut app, 1);
        save(&mut app);
        let saved = shown(&mut app);
        let enter = |app: &mut App| {
            app.scan("SCAN_W_ENTER", true);
            frame(app, 2);
            app.scan("SCAN_W_ENTER", false);
            play_for(app, 1);
        };
        enter(&mut app);
        let taken = shown(&mut app);
        assert!(differing(&taken.0[0], &saved.0[0]) > 0);
        enter(&mut app);
        assert!(matches!(app.play.as_ref().unwrap().mode(), parkan_world::play::Mode::Driving(_)), "aboard");
        app.quick_load();
        alike(&shown(&mut app), &saved, "as it was saved");
        enter(&mut app);
        alike(&shown(&mut app), &taken, "taken again");
    }

    /// The loops playing as a save was made are started again, for the sounds of the play left
    /// behind have all stopped; and the ambient sounds do not wait for the time the player has
    /// gone back by.
    #[test]
    #[ignore = "needs the game install"]
    fn a_quick_load_is_heard() {
        let mut app = app(C03_M02);
        // Which loops play once `ticks` have played, of those that did before.
        let hear = |app: &mut App, ticks: usize, mut playing: BTreeSet<(u64, usize)>| {
            let play = app.play.as_mut().unwrap();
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
        let playing = hear(&mut app, 600, BTreeSet::new());
        assert!(!playing.is_empty(), "the mission has loops");
        save(&mut app);
        let on = hear(&mut app, 1, playing);
        hear(&mut app, 600, BTreeSet::new());
        app.quick_load();
        assert_eq!(hear(&mut app, 1, BTreeSet::new()), on, "the loops that play");
        let now = app.play.as_ref().unwrap().hero.time_ms;
        assert!(app.ambience.as_mut().unwrap().frame(now, false).is_some(), "an ambient sound is due");
    }
}
