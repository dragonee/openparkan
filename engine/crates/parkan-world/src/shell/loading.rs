//! The loading screen between a menu and its mission (`iron3d.dll:0x10069c00`, docs/43, "The
//! loading screen"): *Loading...* over a bar of eight blocks in the middle of a black screen, and
//! what has been done so far listed from the bottom left.

use std::collections::BTreeMap;

/// One thing done on the way into a mission, in the order the engine does them.
///
/// DEPARTURE: docs/43-shell.md#the-loading-screen--read-and-seen -- the lines say what this
/// engine does, with the game's own words where it does the same thing: it reads a mission in
/// another order, and has no line for the engine's, the timer's and the input devices' start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Mission,
    Textures,
    Landscape,
    Models,
    Atmosphere,
    World,
    Buildings,
    Warbots,
    Effects,
    Ai,
    Cameras,
    Upload,
    Gui,
    Done,
}

impl Step {
    pub const ALL: [Step; 14] = [
        Step::Mission,
        Step::Textures,
        Step::Landscape,
        Step::Models,
        Step::Atmosphere,
        Step::World,
        Step::Buildings,
        Step::Warbots,
        Step::Effects,
        Step::Ai,
        Step::Cameras,
        Step::Upload,
        Step::Gui,
        Step::Done,
    ];

    /// Its line: the game's string of that id, or the engine's own words.
    fn words(self) -> (Option<u32>, &'static str) {
        match self {
            Step::Mission => (None, "Mission read..."),
            Step::Textures => (None, "Textures opened..."),
            Step::Landscape => (Some(4506), "Landscape added..."),
            Step::Models => (None, "Models added..."),
            Step::Atmosphere => (Some(4507), "Atmosphere added..."),
            Step::World => (Some(4504), "World created..."),
            Step::Buildings => (Some(4509), "Buildings added..."),
            Step::Warbots => (Some(4511), "Warbots added..."),
            Step::Effects => (None, "Effects added..."),
            Step::Ai => (Some(4514), "AI initialized..."),
            Step::Cameras => (Some(4515), "Cameras initiated..."),
            Step::Upload => (None, "Textures loaded..."),
            Step::Gui => (Some(4502), "GUI initiated..."),
            Step::Done => (Some(4516), "World creation completed..."),
        }
    }

    pub fn line(self, strings: &BTreeMap<u32, String>) -> String {
        let (id, own) = self.words();
        id.and_then(|id| strings.get(&id)).map_or(own, String::as_str).to_owned()
    }

    /// The share of the load done once this step is, 0 to 1.
    pub fn share(self) -> f32 {
        let at = Step::ALL.iter().position(|&s| s == self).map_or(0, |n| n + 1);
        at as f32 / Step::ALL.len() as f32
    }
}

/// The loading screen's lines and bar.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Loading {
    pub title: String,
    pub lines: Vec<String>,
    pub share: f32,
}

impl Loading {
    pub fn new(strings: &BTreeMap<u32, String>) -> Loading {
        let title = strings.get(&5091).cloned().unwrap_or_else(|| "Loading...".to_owned());
        Loading { title, ..Loading::default() }
    }

    /// `step` is done.
    pub fn done(&mut self, step: Step, strings: &BTreeMap<u32, String>) {
        self.lines.push(step.line(strings));
        self.share = step.share();
    }
}
