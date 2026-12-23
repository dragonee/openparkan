//! The order the landscape keeps its objects in, which is the order a radar's scan finds them
//! in (docs/25, "The order a scan finds things in").
//!
//! The landscape files every object standing on it in each cell its sphere covers. An object
//! placed anywhere but where it is (`Terrain.dll:0x1008a9b0` returns at once on the same
//! matrix) is taken out of its cells and put at the end of the cells it covers now
//! (`0x1001f150`). An object standing on a building is the building's child instead, at the end
//! of the building's own list from when it came to the node it stands on.

use parkan_sim::targeting::{Cells, Filed};
use serde::{Deserialize, Serialize};

/// The node an object stands on: a building, by target, its part and the part's node.
type Joint = (usize, usize, usize);

/// Where an object is, as the filing asks: its placement, the building's node it stands on, if
/// it stands on one, and its sphere, a centre and a radius.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: [f32; 3],
    pub turned: [f32; 4],
    pub on: Option<Joint>,
    pub sphere: ([f32; 3], f32),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Object {
    at: [f32; 3],
    turned: [f32; 4],
    on: Option<Joint>,
    cell: [usize; 2],
    /// When it was last put at the end of its lists, counted in filings.
    turn: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Filing {
    turns: u64,
    /// By target.
    objects: Vec<Object>,
    hero: Option<Object>,
}

impl Filing {
    /// Every object as it stands now: the hero, which is not in the world while it rides, and
    /// the targets in their order, which is the order their machines are run in.
    pub fn refile(&mut self, cells: &Cells, hero: Option<Place>, targets: impl Iterator<Item = Place>) {
        self.hero = hero.map(|place| filed_again(&mut self.turns, cells, self.hero, place));
        for (t, place) in targets.enumerate() {
            let object = filed_again(&mut self.turns, cells, self.objects.get(t).copied(), place);
            match self.objects.get_mut(t) {
                Some(slot) => *slot = object,
                None => self.objects.push(object),
            }
        }
    }

    /// Where the scan comes to target `t`.
    pub fn target(&self, t: usize) -> Filed {
        self.objects.get(t).map_or_else(Filed::default, |o| self.filed(o))
    }

    /// Where the scan comes to the hero.
    pub fn hero(&self) -> Filed {
        self.hero.as_ref().map_or_else(Filed::default, |o| self.filed(o))
    }

    fn filed(&self, o: &Object) -> Filed {
        match o.on.and_then(|(b, ..)| self.objects.get(b)) {
            Some(host) => Filed { cell: host.cell, turn: host.turn, aboard: Some(o.turn) },
            None => Filed { cell: o.cell, turn: o.turn, aboard: None },
        }
    }
}

/// An object that was `was`, now at `place`: where it stood, or filed anew.
fn filed_again(turns: &mut u64, cells: &Cells, was: Option<Object>, place: Place) -> Object {
    let Place { at, turned, on, sphere: (centre, radius) } = place;
    if let Some(was) = was.filter(|o| o.on == on) {
        // A building hears nothing of a child that moves about on the node it hangs on.
        if on.is_some() {
            return Object { at, turned, ..was };
        }
        if (was.at, was.turned) == (at, turned) {
            return was;
        }
    }
    *turns += 1;
    let cell = cells.at([centre[0] - radius, centre[1] - radius]);
    Object { at, turned, on, cell, turn: *turns }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CELLS: Cells = Cells { lo: [0.0, 0.0], size: [100.0, 100.0], count: [8, 8] };

    fn place(x: f32, y: f32) -> Place {
        Place { at: [x, y, 0.0], turned: [1.0, 0.0, 0.0, 0.0], on: None, sphere: ([x, y, 0.0], 5.0) }
    }

    /// The targets in the order a scan from the map's corner finds them.
    fn order(filing: &Filing) -> Vec<usize> {
        let mut found: Vec<usize> = (0..filing.objects.len()).collect();
        found.sort_by_key(|&t| filing.target(t).place([0, 0]));
        found
    }

    #[test]
    fn a_still_object_keeps_its_turn_and_a_moved_one_goes_to_the_end_of_its_cell() {
        let mut filing = Filing::default();
        let mut at = [place(120.0, 120.0), place(130.0, 130.0), place(140.0, 140.0)];
        filing.refile(&CELLS, None, at.into_iter());
        assert_eq!(order(&filing), [0, 1, 2], "as they were made");
        at[0] = place(121.0, 120.0);
        filing.refile(&CELLS, None, at.into_iter());
        assert_eq!(order(&filing), [1, 2, 0]);
        filing.refile(&CELLS, None, at.into_iter());
        assert_eq!(order(&filing), [1, 2, 0], "nobody moved");
        at[1].turned = [0.0, 0.0, 0.0, 1.0];
        filing.refile(&CELLS, None, at.into_iter());
        assert_eq!(order(&filing), [2, 0, 1], "a turn on the spot is a move");
    }

    #[test]
    fn an_object_on_a_building_is_found_after_it_and_walks_about_it_unheard() {
        let mut filing = Filing::default();
        let aboard = |x: f32, node: usize| Place { on: Some((1, 0, node)), ..place(x, 150.0) };
        let mut at = [place(420.0, 150.0), place(150.0, 150.0), aboard(150.0, 2), aboard(155.0, 2)];
        filing.refile(&CELLS, None, at.into_iter());
        assert_eq!(order(&filing), [1, 2, 3, 0]);
        at[2] = aboard(151.0, 2);
        filing.refile(&CELLS, None, at.into_iter());
        assert_eq!(order(&filing), [1, 2, 3, 0], "on the same node");
        at[2] = aboard(152.0, 3);
        filing.refile(&CELLS, None, at.into_iter());
        assert_eq!(order(&filing), [1, 3, 2, 0], "hung on another");
        at[3] = place(120.0, 150.0);
        filing.refile(&CELLS, None, at.into_iter());
        assert_eq!(order(&filing), [1, 2, 3, 0], "back on the ground, at the end of the cell");
    }
}
