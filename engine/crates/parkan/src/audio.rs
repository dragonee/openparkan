//! Sound: the effects' cues played from `sounds.lib` through kira, the voices the game
//! queues, a mission's ambient theme, and the music, the CD's tracks as Ogg files.

use std::collections::{HashMap, VecDeque};
use std::io::Cursor;
use std::path::Path;
use std::time::Duration;

use glam::Vec3;
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::sound::streaming::{StreamingSoundData, StreamingSoundHandle};
use kira::sound::{FromFileError, PlaybackState};
use kira::track::{TrackBuilder, TrackHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Panning, Tween};
use parkan_formats::nres::Archive;
use parkan_formats::{fault, gamedir};
use parkan_sim::effects::{Cue, CueKind};
use parkan_world::music::Cd;
use parkan_world::resources::Sound;

use crate::notice;

pub struct Audio {
    /// What the sounds and the music play through, each at its own volume.
    sounds_track: TrackHandle,
    music_track: TrackHandle,
    /// The device, open for as long as anything plays.
    _manager: AudioManager<DefaultBackend>,
    archive: Archive,
    sounds: HashMap<String, Option<StaticSoundData>>,
    /// Sounds from any archive, by library and member.
    named: HashMap<(std::path::PathBuf, String), Option<StaticSoundData>>,
    /// The voice queue (`ISoundServer` slot 4): what waits, and what plays.
    voices: VecDeque<StaticSoundData>,
    voice: Option<StaticSoundHandle>,
    /// The mission's theme, and what [`Audio::play_now`] has started.
    theme: Option<StaticSoundHandle>,
    whole: Vec<StaticSoundHandle>,
    /// The effects' loops playing, by instance and emitter.
    loops: HashMap<(u64, usize), StaticSoundHandle>,
    /// The last one-shot each emitter played, which it stops before playing again.
    onces: HashMap<(u64, usize), StaticSoundHandle>,
    /// The CD track playing.
    music: Option<StreamingSoundHandle<FromFileError>>,
    /// The rain's background sound, by its name.
    rain: Option<(String, StaticSoundHandle)>,
}

/// How loud a cue is heard `distance` away, as Direct3D Sound hears a buffer whose
/// minimum distance is `near` and maximum `far` (docs/11, "How a sound is heard"): whole
/// within `near`, then `near ÷ (near + R × (d − near))` with the listener's rolloff R of 1,
/// and **nothing past `far`**: every buffer is made with `DSBCAPS_MUTE3DATMAXDISTANCE`
/// (`Ngi32.dll:0x1000e1cf`), and the game itself stops a sound that is past its far distance
/// before DirectSound has to ([`past`]).
pub fn gain(distance: f32, near: f32, far: f32) -> f32 {
    if past(distance, far) {
        0.0
    } else if distance <= near {
        1.0
    } else {
        near.max(0.0) / (near.max(0.0) + ROLLOFF * (distance - near.max(0.0)))
    }
}

/// Whether a sound `distance` from the listener is past its far distance
/// (`Ngi32.dll:0x1000e51b`): a one-shot is then ended, and a loop's buffer is stopped where it
/// stands and played on from there once it is back inside (`0x1000e817`–`0x1000e8cf`).
pub fn past(distance: f32, far: f32) -> bool {
    distance > far
}

/// The listener's rolloff factor: 1 as its object is made (`Ngi32.dll:0x1000d123`), and the
/// one call of its setter passes the flags alone (`World3D.dll:0x10013c34`).
const ROLLOFF: f32 = 1.0;

/// Where a sound `offset` from the listener sits between the speakers, −1 hard left to 1 hard
/// right, for a listener whose front and top are the camera's forward and up
/// (`Ngi32.dll:0x1000d567`–`0x1000d5c9`), so whose right is `front × top`.
///
/// Every buffer asks for `DS3DALG_NO_VIRTUALIZATION` (`0x1000e1c3`): *documented* by Microsoft
/// as plain stereo panning in which a sound 90° to the left comes out of the left speaker
/// alone, one 90° to the right out of the right alone, and the vertical axis is ignored but
/// for the distance. So the offset is laid into the listener's own level plane first, and what
/// is left of it is weighed against the right: a sound straight above or below, or at the
/// listener's own place, is in the middle, and one behind pans as its mirror image in front
/// does and is no quieter for it.
///
/// STAND-IN: docs/11-effects/evidence/sounds.md#how-a-sound-is-heard -- the curve between
/// the middle and either side is Microsoft's own mixer's, which is not one of the game's
/// files: the sine of the bearing is taken, the one curve that meets both documented ends.
/// And the Doppler shift is not played: the game hands both the listener's and each sound's
/// velocity over with a Doppler factor of 1.
pub fn pan(offset: Vec3, right: Vec3, up: Vec3) -> f32 {
    let up = up.normalize_or_zero();
    let level = offset - up * offset.dot(up);
    level.normalize_or_zero().dot(right.normalize_or_zero()).clamp(-1.0, 1.0)
}

/// A volume of so many per cent in decibels, nothing at 0.
fn level(percent: u8) -> f32 {
    let share = f32::from(percent.min(100)) / 100.0;
    (20.0 * share.log10()).max(Decibels::SILENCE.0)
}

/// How long a playing sound takes to reach its new gain and pan.
const MOVE_TWEEN: Duration = Duration::from_millis(30);

impl Audio {
    /// The audio device and `sounds.lib`, or `None` when either is missing, which the menus say.
    pub fn open(game: &Path) -> Option<Audio> {
        let archive = gamedir::resolve(game, "sounds.lib")
            .ok_or_else(|| "the game has no sounds.lib".to_owned())
            .and_then(|path| Archive::open(&path).map_err(|e| e.to_string()))
            .map_err(|e| notice::no_sounds(&e))
            .ok()?;
        let made = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default())
            .map_err(|e| e.to_string())
            .and_then(|mut manager| {
                let mut track = || manager.add_sub_track(TrackBuilder::new()).map_err(|e| e.to_string());
                Ok((track()?, track()?, manager))
            });
        match made {
            Ok((sounds_track, music_track, manager)) => {
                let mut audio = Audio {
                    sounds_track,
                    music_track,
                    _manager: manager,
                    archive,
                    sounds: HashMap::new(),
                    named: HashMap::new(),
                    voices: VecDeque::new(),
                    voice: None,
                    theme: None,
                    whole: Vec::new(),
                    loops: HashMap::new(),
                    onces: HashMap::new(),
                    music: None,
                    rain: None,
                };
                audio.set_volumes(&crate::prefs::load(game));
                Some(audio)
            }
            Err(e) => {
                notice::no_sound_device(&e);
                None
            }
        }
    }

    /// The sounds and the music at the volumes set in the menus.
    ///
    /// STAND-IN: docs/34-progression/evidence/sound.md#music-the-cds-tracks -- how the
    /// system's mixer turns the share the game hands it into loudness is not read: a volume is
    /// taken as the share of the wave's height that is heard, half of it 6 dB down.
    pub fn set_volumes(&mut self, settings: &parkan_world::shell::Settings) {
        let tween = Tween { duration: MOVE_TWEEN, ..Default::default() };
        for (track, percent) in
            [(&mut self.sounds_track, settings.sounds), (&mut self.music_track, settings.music)]
        {
            track.set_volume(Decibels(level(percent)), tween);
        }
    }

    /// Everything playing stands still, or goes on from where it stood.
    pub fn pause(&mut self, paused: bool) {
        for track in [&mut self.sounds_track, &mut self.music_track] {
            if paused { track.pause(Tween::default()) } else { track.resume(Tween::default()) }
        }
    }

    fn sound(&mut self, name: &str) -> Option<StaticSoundData> {
        let key = name.to_ascii_lowercase();
        if let Some(found) = self.sounds.get(&key) {
            return found.clone();
        }
        let loaded = self
            .archive
            .entries
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case(name))
            .and_then(|e| self.archive.read(e).ok())
            .and_then(|bytes| StaticSoundData::from_cursor(Cursor::new(bytes.to_vec())).ok());
        self.sounds.insert(key, loaded.clone());
        loaded
    }

    fn named(&mut self, sound: &Sound) -> Option<StaticSoundData> {
        let key = (sound.library.clone(), sound.member.to_ascii_lowercase());
        if let Some(found) = self.named.get(&key) {
            return found.clone();
        }
        let loaded =
            sound.read().ok().and_then(|bytes| StaticSoundData::from_cursor(Cursor::new(bytes)).ok());
        self.named.insert(key, loaded.clone());
        loaded
    }

    /// A voice, queued behind the ones playing: it starts at once only when none waits
    /// (`services.dll:0x10011ab0`), and each starts once the one before it has stopped
    /// (`0x100119e0`).
    pub fn queue(&mut self, sound: &Sound) {
        if let Some(data) = self.named(sound) {
            self.voices.push_back(data);
            self.update();
        }
    }

    /// A sound played at once, past the queue (`0x10011bb0`).
    pub fn play_now(&mut self, sound: &Sound) {
        if let Some(data) = self.named(sound) {
            self.whole.retain(|h| h.state() != PlaybackState::Stopped);
            self.whole.extend(self.sounds_track.play(data).ok());
        }
    }

    /// The theme, the voice that plays and every other sound with no place in the world stop, as
    /// the briefing's end has them (`Ngi32.dll:0x1000ce00`, `0x1000eb30`).
    pub fn hush(&mut self) {
        for mut handle in self.theme.take().into_iter().chain(self.voice.take()).chain(self.whole.drain(..)) {
            handle.stop(Tween::default());
        }
    }

    /// A mission's theme, from its load on, under the briefing (`iron3d.dll:0x1005e2e1`), whose
    /// end starts it again (`0x10030fca`). It loops because its descriptor is
    /// type 5: that binding case hands the sound flag 2 (`services.dll:0x10009ae3`) where
    /// type 4 hands 0, and the play passes bit 1 on as `DSBPLAY_LOOPING`
    /// (`Ngi32.dll:0x1000eb15`). See docs/34, "Ambient sound".
    pub fn theme(&mut self, sound: &Sound) {
        if let Some(mut handle) = self.theme.take() {
            handle.stop(Tween::default());
        }
        if let Some(data) = self.named(sound) {
            self.theme = self.sounds_track.play(data.loop_region(..)).ok();
        }
    }

    /// The CD: a track played from its file, or silence. Returns a started track's length in
    /// milliseconds, 0 for one that cannot be played.
    pub fn cd(&mut self, command: &Cd) -> Option<f64> {
        if let Some(mut playing) = self.music.take() {
            playing.stop(Tween::default());
        }
        let Cd::Play { path, .. } = command else { return None };
        // A looping track is played again by the player, 2 s after it ends.
        let started =
            StreamingSoundData::from_file(path).map_err(|e| fault!("no music: {e}")).ok().and_then(|data| {
                let length = data.duration().as_secs_f64() * 1000.0;
                self.music_track.play(data).ok().map(|handle| (handle, length))
            });
        match started {
            Some((handle, length)) => {
                self.music = Some(handle);
                Some(length)
            }
            None => Some(0.0),
        }
    }

    /// Start the next queued voice once the one playing has stopped.
    pub fn update(&mut self) {
        let done = self.voice.as_ref().is_none_or(|h| h.state() == PlaybackState::Stopped);
        if done && let Some(next) = self.voices.pop_front() {
            self.voice = self.sounds_track.play(next).ok();
        }
    }

    /// The rain's background sound at `decibels`, or none: `CRain` makes it from `sounds.lib`
    /// and plays it as it is made, sets its volume from the rain's intensity every takt, and
    /// stops it as it goes (`Terrain.dll:0x10075e37`, `0x100765d0`, `0x100761a0`).
    ///
    /// It is a loop, heard alike from everywhere, by the flags it is made with, `0x102`
    /// (docs/10, "Rain"): the 3D sound's slot 7 makes a plain buffer of them
    /// (`Ngi32.dll:0x1000cab0`, `0x1000e980`) -- `0x100` asks for `DSBCAPS_CTRLVOLUME` and is
    /// what its volume slot waits for (`0x1000eb7e`), `0x2` is the `DSBPLAY_LOOPING` its play
    /// hands the buffer (`0x1000eb15`-`0x1000eb25`), and no flag of that object asks for
    /// `DSBCAPS_CTRL3D`, so nothing places it.
    pub fn rain(&mut self, sound: Option<(String, f32)>) {
        let Some((name, decibels)) = sound else {
            if let Some((_, mut handle)) = self.rain.take() {
                handle.stop(Default::default());
            }
            return;
        };
        let volume = Decibels(decibels.max(Decibels::SILENCE.0));
        match self.rain.as_mut() {
            Some((playing, handle)) if *playing == name => {
                handle.set_volume(volume, Tween { duration: MOVE_TWEEN, ..Default::default() });
            }
            _ => {
                if let Some((_, mut old)) = self.rain.take() {
                    old.stop(Default::default());
                }
                let Some(data) = self.sound(&name) else { return };
                if let Ok(handle) = self.sounds_track.play(data.volume(volume).loop_region(..)) {
                    self.rain = Some((name, handle));
                }
            }
        }
    }

    /// Play `cue` as heard at `eye`, whose right is `right` and whose top is `up`: the camera
    /// the frame is drawn through, which `stdRenderGame` makes the listener every frame
    /// (`World3D.dll:0x10013c34`).
    pub fn play(&mut self, cue: &Cue, eye: Vec3, right: Vec3, up: Vec3) {
        let offset = cue.position - eye;
        let distance = offset.length();
        let volume = Decibels((20.0 * gain(distance, cue.near, cue.far).log10()).max(Decibels::SILENCE.0));
        let pan = Panning(pan(offset, right, up));
        match cue.kind {
            CueKind::Stop => {
                if let Some(mut handle) = self.loops.remove(&cue.key) {
                    handle.stop(Default::default());
                }
            }
            // A playing sound follows its emitter each update; a one-shot past its far
            // distance is ended (`Ngi32.dll:0x1000e51b`), and a loop is stopped where it stands
            // and plays on from there once it is back inside (`0x1000e817`–`0x1000e8cf`).
            CueKind::Move => {
                let tween = Tween { duration: MOVE_TWEEN, ..Default::default() };
                if let Some(handle) = self.loops.get_mut(&cue.key) {
                    if past(distance, cue.far) {
                        handle.pause(Tween::default());
                    } else {
                        handle.set_volume(volume, tween);
                        handle.set_panning(pan, tween);
                        handle.resume(Tween::default());
                    }
                }
                let done = self.onces.get(&cue.key).is_some_and(|h| h.state() == PlaybackState::Stopped);
                if done {
                    self.onces.remove(&cue.key);
                } else if let Some(handle) = self.onces.get_mut(&cue.key) {
                    if past(distance, cue.far) {
                        handle.stop(Default::default());
                        self.onces.remove(&cue.key);
                    } else {
                        handle.set_volume(volume, tween);
                        handle.set_panning(pan, tween);
                    }
                }
            }
            CueKind::Loop => {
                let Some(sound) = self.sound(&cue.sound) else { return };
                if let Ok(mut handle) =
                    self.sounds_track.play(sound.volume(volume).panning(pan).loop_region(..))
                {
                    // Marked to play past its far distance, its buffer is not started until
                    // it is inside (`0x1000e874`).
                    if past(distance, cue.far) {
                        handle.pause(Tween::default());
                    }
                    self.loops.insert(cue.key, handle);
                }
            }
            CueKind::Once => {
                if let Some(mut old) = self.onces.remove(&cue.key) {
                    old.stop(Default::default());
                }
                if past(distance, cue.far) {
                    return;
                }
                let Some(sound) = self.sound(&cue.sound) else { return };
                if let Ok(handle) = self.sounds_track.play(sound.volume(volume).panning(pan)) {
                    self.onces.insert(cue.key, handle);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs the game install"]
    fn every_sound_in_sounds_lib_decodes() {
        let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let archive = Archive::open(&gamedir::resolve(&game, "sounds.lib").unwrap()).unwrap();
        let bad: Vec<&str> = archive
            .entries
            .iter()
            .filter(|e| StaticSoundData::from_cursor(Cursor::new(archive.read(e).unwrap().to_vec())).is_err())
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(archive.entries.len(), 167);
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    #[ignore = "needs the game install"]
    fn every_cd_track_the_player_can_pick_opens_as_ogg_vorbis() {
        let game = gamedir::find(None).expect("a Parkan install: set PARKAN_DIR");
        let mut cd = parkan_world::music::CdPlayer::open(&game, 1);
        let mut tracks = std::collections::BTreeMap::new();
        for _ in 0..200 {
            if let Some(Cd::Play { track, path, looping }) = cd.random(false) {
                assert!(!looping);
                let data = StreamingSoundData::from_file(&path).expect("an Ogg Vorbis track");
                tracks.entry(track).or_insert_with(|| data.duration().as_secs_f64());
            }
        }
        // docs/34: tracks 2 to 10, 223 to 317 s long.
        assert_eq!(tracks.keys().copied().collect::<Vec<_>>(), (2..=10).collect::<Vec<u32>>());
        assert!(tracks.values().all(|&s| (220.0..320.0).contains(&s)), "{tracks:?}");
    }

    #[test]
    fn a_volume_is_the_share_of_the_waves_height() {
        assert_eq!(level(100), 0.0);
        assert!((level(50) + 6.0206).abs() < 1e-3);
        assert!((level(10) + 20.0).abs() < 1e-3);
        assert_eq!(level(0), Decibels::SILENCE.0);
    }

    #[test]
    fn a_cue_is_whole_inside_its_near_distance_and_falls_as_near_over_distance_to_its_far() {
        assert_eq!(gain(5.0, 10.0, 80.0), 1.0);
        assert_eq!(gain(20.0, 10.0, 80.0), 0.5, "6 dB a doubling");
        assert_eq!(gain(40.0, 10.0, 80.0), 0.25);
        assert_eq!(gain(80.0, 10.0, 80.0), 0.125, "at its far distance it is still heard");
        // Past it nothing is: the buffer mutes at its maximum distance, and the game stops it.
        assert!(past(80.5, 80.0) && !past(80.0, 80.0));
        assert_eq!(gain(90.0, 10.0, 80.0), 0.0);
        assert_eq!(gain(1000.0, 10.0, 80.0), 0.0);
    }

    /// Plain stereo panning, as the buffers ask for it: all of a sound 90° to one side is in
    /// that speaker, height does not move it, and a sound behind is not told from one in front.
    #[test]
    fn a_sound_pans_by_its_bearing_in_the_listeners_level_plane() {
        // A listener looking north, standing level: right is east.
        let (front, up) = (Vec3::Y, Vec3::Z);
        let right = front.cross(up);
        assert_eq!(right, Vec3::X, "the listener's right is its front crossed with its top");
        let near = |a: f32, b: f32| (a - b).abs() < 1e-6;
        assert!(near(pan(Vec3::new(5.0, 0.0, 0.0), right, up), 1.0), "90° right: the right speaker alone");
        assert!(near(pan(Vec3::new(-5.0, 0.0, 0.0), right, up), -1.0), "90° left: the left alone");
        assert!(near(pan(Vec3::new(0.0, 7.0, 0.0), right, up), 0.0), "ahead");
        assert!(near(pan(Vec3::new(0.0, -7.0, 0.0), right, up), 0.0), "behind");
        // The vertical axis is ignored: a sound to the right and high above is still hard right,
        // where its direction against the right alone would bring it halfway in.
        assert!(near(pan(Vec3::new(3.0, 0.0, 30.0), right, up), 1.0));
        // Straight overhead, and at the listener's own place, there is no bearing: the middle.
        assert_eq!(pan(Vec3::new(0.0, 0.0, 9.0), right, up), 0.0);
        assert_eq!(pan(Vec3::ZERO, right, up), 0.0);
        // Behind and to the right pans as its mirror image in front does.
        let ahead = pan(Vec3::new(1.0, 1.0, 0.0), right, up);
        assert!(near(ahead, 0.5_f32.sqrt()) && near(pan(Vec3::new(1.0, -1.0, 0.0), right, up), ahead));
        // A listener rolled on its side takes its own top, not the world's.
        assert!(near(pan(Vec3::new(0.0, 0.0, 4.0), Vec3::Z, Vec3::NEG_X), 1.0));
    }
}
