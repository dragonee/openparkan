//! How the graphics are doing: what their library reports of them while the program runs, and the
//! frames the window does not give.
//!
//! The library's own answer to an error nobody asks after is a panic. Here an error is logged and
//! the game goes on, a frame the poorer; what ends it is the card's being gone or out of memory,
//! or a window that has given no frame for [`PATIENCE`], and it ends with words.

use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use anyhow::{Error, anyhow};
use parkan_formats::fault;
use wgpu::CurrentSurfaceTexture as Got;

/// How long a window that is up may go without a frame, and how often it is asked meanwhile: a
/// computer put to sleep wakes up with the time gone by and no more than that.
const PATIENCE: Duration = Duration::from_secs(10);
const ASKED: u32 = 100;
/// How long a round of the loop waits that has no frame to wait for. The loop asks for the next at
/// once, and would go round as fast as it could.
const PACE: Duration = Duration::from_millis(15);

/// What a player is told whose window could not be opened or drawn in.
pub const NEEDS: &str = if cfg!(target_os = "macos") {
    "openparkan cannot draw on this computer. It needs a graphics card that has Metal."
} else if cfg!(windows) {
    "openparkan cannot draw on this computer. It needs a graphics card that has Direct3D 12 or Vulkan, \
     and the card's own driver: installing the newest one from its maker is the first thing to try."
} else {
    "openparkan cannot draw on this computer. It needs a graphics card that has Vulkan, and its \
     driver: installing your distribution's Vulkan driver for the card is the first thing to try."
};

/// What they are told where the system draws with the processor, for want of a card.
pub const NO_CARD: &str = "No graphics card could be used, so the processor draws the game, and slowly. \
                           Installing the card's own driver is the first thing to try.";

/// What to do about a frame that was not given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cure {
    /// Set the window's surface up again.
    Configure,
    /// Nothing but to ask again later.
    Wait,
}

pub struct Health {
    device: Option<wgpu::Device>,
    /// Why nothing more will be drawn, once that is so.
    over: Arc<OnceLock<String>>,
    /// Since when the window has had no frame to give though it is up, and how often it was asked.
    without: Option<(Instant, u32)>,
}

impl Health {
    /// Of `device`, whose errors are heard from now on.
    pub fn of(device: &wgpu::Device) -> Health {
        let over = Arc::new(OnceLock::new());
        let lost = Arc::clone(&over);
        device.set_device_lost_callback(move |why, said| {
            fault!("the graphics card is lost ({why:?}): {said}");
            let _ = lost.set(format!("The graphics card stopped answering. {said}"));
        });
        let out = Arc::clone(&over);
        device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
            fault!("graphics: {e}");
            if matches!(e, wgpu::Error::OutOfMemory { .. }) {
                let _ = out.set("The graphics card has no memory left.".to_owned());
            }
        }));
        Health { device: Some(device.clone()), over, without: None }
    }

    /// Why the program cannot go on drawing, if it cannot.
    pub fn over(&self) -> Option<Error> {
        self.over.get().map(|why| {
            anyhow!("{why}").context(
                "The graphics have failed, and the game cannot go on. Start openparkan again. If this \
                 comes back, update the graphics card's driver.",
            )
        })
    }

    /// A frame was given.
    pub fn frame(&mut self) {
        self.without = None;
    }

    /// The window was not asked: nobody sees it. What it gave none of before says nothing of it
    /// now.
    pub fn unasked(&mut self) {
        self.without = None;
    }

    /// No frame was given but `got`, `shown` telling whether the window is up to have one. This
    /// waits a little, so that no round without a frame follows on another at once.
    pub fn no_frame(&mut self, got: &Got, shown: bool) -> Cure {
        // That the card is gone is told by the library when it is asked how far it has come.
        if let Some(device) = &self.device {
            let _ = device.poll(wgpu::PollType::Poll);
        }
        std::thread::sleep(PACE);
        self.missed(got, shown, Instant::now())
    }

    fn missed(&mut self, got: &Got, shown: bool, now: Instant) -> Cure {
        // Covered by another window, put away or on another desktop, it has no frame and needs
        // none. Wayland says so by letting the time run out, and by nothing else.
        if matches!(got, Got::Occluded | Got::Timeout) {
            self.without = None;
            return Cure::Wait;
        }
        if !shown {
            self.without = None;
            return Cure::Configure;
        }
        let (since, asked) = self.without.get_or_insert_with(|| {
            fault!("the window gives no frame: {got:?}");
            (now, 0)
        });
        *asked += 1;
        if now - *since > PATIENCE && *asked > ASKED {
            let seconds = PATIENCE.as_secs();
            let _ =
                self.over.set(format!("The window has given nothing to draw on for {seconds} s ({got:?})."));
        }
        Cure::Configure
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn health() -> Health {
        Health { device: None, over: Arc::default(), without: None }
    }

    #[test]
    fn a_window_that_gives_no_frame_is_set_up_again_and_given_up_in_the_end() {
        let (mut health, start) = (health(), Instant::now());
        for tenth in 0..=100 {
            let now = start + Duration::from_millis(tenth * 100);
            assert_eq!(health.missed(&Got::Outdated, true, now), Cure::Configure);
            assert!(health.over().is_none(), "{tenth} tenths of a second");
        }
        health.missed(&Got::Lost, true, start + Duration::from_secs(11));
        assert!(format!("{:#}", health.over().unwrap()).contains("for 10 s"));
    }

    #[test]
    fn one_frame_and_the_count_begins_again() {
        let (mut health, start) = (health(), Instant::now());
        for second in 0..3600 {
            health.missed(&Got::Outdated, true, start + Duration::from_secs(second));
            if second % 8 == 0 {
                health.frame();
            }
        }
        assert!(health.over().is_none());
    }

    #[test]
    fn a_window_that_is_covered_or_put_away_can_wait_for_ever() {
        let (mut health, start) = (health(), Instant::now());
        for second in 0..3600 {
            let now = start + Duration::from_secs(second);
            assert_eq!(health.missed(&Got::Occluded, true, now), Cure::Wait);
            assert_eq!(health.missed(&Got::Timeout, true, now), Cure::Wait);
            assert_eq!(health.missed(&Got::Outdated, false, now), Cure::Configure);
        }
        assert!(health.over().is_none());
    }

    /// As one is that gives no frame while it is put away, and none at first as it comes back.
    #[test]
    fn a_window_hidden_for_a_minute_is_not_one_that_gave_nothing_for_a_minute() {
        let (mut health, start) = (health(), Instant::now());
        let asked = |from: u64, health: &mut Health| {
            for n in 0..150 {
                health.missed(&Got::Outdated, true, start + Duration::from_secs(from) + PACE * n);
            }
        };
        asked(0, &mut health);
        health.unasked();
        asked(60, &mut health);
        assert!(health.over().is_none());
    }

    #[test]
    fn a_computer_that_slept_is_not_a_window_that_gave_nothing() {
        let (mut health, start) = (health(), Instant::now());
        health.missed(&Got::Outdated, true, start);
        health.missed(&Got::Outdated, true, start + Duration::from_secs(8 * 3600));
        assert!(health.over().is_none());
    }
}
