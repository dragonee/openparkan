//! What Esc's key going down puts away before its binding, `CMD_ROLLBACK_STATE`, sees it.
//!
//! A key-down reaches the game's input listeners first (`iron3d.dll:0x100a0eb8`), in every
//! view state but 0, and the first to answer 1 keeps it from the bindings (`0x100a0fe5`). The
//! game's own listener's key-down handler (`0x10070db0`, slot 0 of `0x100e6490`) answers Esc
//! for the first layer up, in this order. See `docs/40-command-mode.md`, "Input".

use parkan_sim::orders::State;

use super::Cockpit;
use crate::pick::{Pending, PendingKind};
use crate::play::{Mode, Play};

/// A layer Esc puts away, one a press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// The objectives screen closes (`0x10070e85`).
    Objectives,
    /// A building being placed is cancelled, as the right button cancels it (`0x10070ed1`).
    Placement,
    /// The message box is hidden, as `CMD_PAGER` hides it (`0x10070eef`, 729).
    MessageBox,
    /// The wingman menu has the tilde's 740 (`0x10070f3f`-`0x10070f86`): it closes, or with
    /// wingmen picked goes on to their orders.
    Wingmen,
    /// In the commander's view, the open satellite map closes (`0x10071027`).
    Map,
    /// In the commander's view, the panel turns from its page to page 0 (`0x1007104b`).
    Page,
}

/// What is up as Esc goes down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Up {
    pub objectives: bool,
    pub placing: bool,
    pub message_box: bool,
    pub wingmen: bool,
    /// View state 2, the commander's view.
    pub commander_view: bool,
    pub map: bool,
    /// The panel's page is not 0.
    pub page: bool,
}

/// The layer Esc takes, or none, when the binding has it and rolls the mode back.
pub fn peel(up: Up) -> Option<Layer> {
    if up.objectives {
        Some(Layer::Objectives)
    } else if up.placing {
        Some(Layer::Placement)
    } else if up.message_box {
        Some(Layer::MessageBox)
    } else if up.wingmen {
        Some(Layer::Wingmen)
    } else if up.commander_view && up.map {
        Some(Layer::Map)
    } else if up.commander_view && up.page {
        Some(Layer::Page)
    } else {
        None
    }
}

impl Cockpit {
    /// Esc going down while the mission is played: the first layer up is put away, and whether
    /// there was one. With the game menu at the front the handler passes over them all (the
    /// `0x10044190` tests), but the menu's save page takes the key, typed into or not, and does
    /// nothing with it (`0x10065be0`): *Cancel* is the way off it.
    ///
    /// DEPARTURE: docs/31-packages.md#the-wingman-menu-from-first-person--read-and-measured -- the
    /// game takes the key for a wingman menu left open in a command view or a building's screen
    /// too, where 740 does nothing, so that Esc does not lead out. Here it is passed over there.
    pub fn escape(&mut self, play: &mut Play) -> bool {
        if play.mode() == Mode::GameMenu {
            return self.saves.is_some();
        }
        let building = |p: &Pending| matches!(p.kind, PendingKind::Build(_));
        let up = Up {
            objectives: self.objectives.up,
            placing: play.commander.ghost.is_some() || play.commander.pending.as_ref().is_some_and(building),
            message_box: self.messages.on_screen(play.hero.time_ms),
            wingmen: play.selector.state != State::Off
                && matches!(play.mode(), Mode::OnFoot | Mode::Driving(_) | Mode::Manual(_)),
            commander_view: play.mode().commands(),
            map: self.map.open,
            page: self.commander.page != 0,
        };
        match peel(up) {
            Some(Layer::Objectives) => self.objectives.close(),
            Some(Layer::Placement) => play.cancel_placement(),
            Some(Layer::MessageBox) => self.messages.pager(),
            // Shift is asked only as the tilde opens the menu.
            Some(Layer::Wingmen) => play.selector.tilde(false, play.wingmen().len()),
            Some(Layer::Map) => self.map.toggle(),
            Some(Layer::Page) => self.commander.page = 0,
            None => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esc_peels_the_layers_in_the_games_order_before_leaving() {
        let mut up = Up {
            objectives: true,
            placing: true,
            message_box: true,
            wingmen: true,
            commander_view: true,
            map: true,
            page: true,
        };
        let mut peeled = Vec::new();
        while let Some(layer) = peel(up) {
            peeled.push(layer);
            match layer {
                Layer::Objectives => up.objectives = false,
                Layer::Placement => up.placing = false,
                Layer::MessageBox => up.message_box = false,
                Layer::Wingmen => up.wingmen = false,
                Layer::Map => up.map = false,
                Layer::Page => up.page = false,
            }
        }
        assert_eq!(
            peeled,
            [Layer::Objectives, Layer::Placement, Layer::MessageBox, Layer::Wingmen, Layer::Map, Layer::Page]
        );
    }

    #[test]
    fn the_map_and_the_page_are_the_commanders_view_alone() {
        let up = Up { map: true, page: true, ..Up::default() };
        assert_eq!(peel(up), None, "in the cockpit the binding has Esc");
        assert_eq!(peel(Up { message_box: true, ..up }), Some(Layer::MessageBox), "in any view");
    }
}
