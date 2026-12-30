//! The interface's mode stack: what the player boards, drives, commands and looks from, and the
//! way back (docs/39).

use glam::Vec3;
use parkan_formats::landmesh::FLAGS_LIQUID_BED_BIT;
use parkan_formats::mission::{KIND_BUILDING, KIND_UNIT};
use parkan_sim::behaviour::Task;

use super::{
    BOARDABLE_SIZE, CAPTURE_REACH, Driving, LEAVE_DROP, LEAVE_FLYER_HEIGHT, LEAVE_PLACES,
    MESSAGE_FLYER_TAKEN, Mode, Play, STRING_RISK_AREA, TOWERS, VOICE_RISK_AREA, VOICE_SELECTED_B,
    clear_orders, leave_yaw, turret_alive,
};
use crate::hero::Reach;
use crate::progress::Say;
use crate::robot::{ByTarget, Robot};

impl Play {
    /// The mode at the front of the interface's stack.
    pub fn mode(&self) -> Mode {
        self.modes.last().copied().unwrap_or(Mode::OnFoot)
    }

    /// The mode the world is viewed in: the front, or under the game menu the mode below it,
    /// whose view state the menu keeps (`0x100645e0`–`0x10064680` set none but 2 for a
    /// command view, which it was already).
    pub fn view_mode(&self) -> Mode {
        self.modes.iter().rev().copied().find(|m| *m != Mode::GameMenu).unwrap_or(Mode::OnFoot)
    }

    /// `CMD_GAME_MENU` (748, F3, `0x10072359`), the commander column's Game menu button
    /// (`0x10084674`) and Esc on foot: while the mission is played, and not while a building is
    /// being placed (cursor state 8), mode 7 is pushed, or with the menu up the stack is rolled
    /// back, closing it. Into 7 from on foot or a driven unit (`0x100645e0`, `0x10064620`) the
    /// unit's manual controller is switched off and the keyboard cleared; from a command view
    /// (`0x10064650`) only the menu shows. Showing it pauses the game.
    pub fn game_menu(&mut self) -> bool {
        if self.progression.as_ref().is_some_and(|p| p.progress.outcome.is_some())
            || self.commander.ghost.is_some()
        {
            return false;
        }
        if self.mode() == Mode::GameMenu {
            return self.roll_back();
        }
        if matches!(self.mode(), Mode::OnFoot | Mode::Driving(_) | Mode::Manual(_)) {
            self.release_keys();
        }
        self.modes.push(Mode::GameMenu);
        true
    }

    /// What the game frame does to the stack when a mode's unit or building will not bear it
    /// (docs/39, "What the frame rolls back"), in its order:
    ///
    /// 1. A unit's record gone (`0x1007d6e0` → `0x10062830`): its mode at the front is rolled
    ///    back, through any below that names it too.
    /// 2. The bot the hero boarded, gone or its turret's body shot to nothing though the bot goes
    ///    on (`0x1005eab3`-`0x1005eacf`): back to mode 0, through any command view or
    ///    telepresence standing on it, the hero put out beside it untested.
    /// 3. At the frame's end the driven unit, in telepresence and in an HQ's view, once its
    ///    turret's body has no life (`0x1005ecc6`-`0x1005ecdb`): one mode back.
    /// 4. The view's building, in a bunker's view and at a tower's guns
    ///    (`0x1005ece0`-`0x1005ed37`): one mode back once it is building itself, its turret has no
    ///    life, it is destroyed, or it is another clan's.
    ///
    /// DEPARTURE: docs/39-boarding/evidence.md#what-the-frame-rolls-back -- the game's first step
    /// tests each place of the stack once as it counts, so telepresence beneath its own unit's
    /// command view is passed over as the view above it goes: the front is left naming a record
    /// already freed, no unit driven and the dead HQ's own camera drawn, until Esc. Here both go.
    /// And a right click that drops the selection in a command view clears what steps 3 and 4
    /// ask (`0x1008fbfc`, `0x1008fc45`), which are asked here whether it did or not.
    pub(super) fn tend_modes(&mut self) {
        // A building's screen opened from telepresence leaves the view's unit the one driven, and
        // front mode 5 is among those its loss rolls back (`0x100755ad`); the unit's own mode
        // below goes with it, as the stack's removal finds it at the front (`0x100628f1`).
        let lost = match self.mode() {
            Mode::Driving(_) | Mode::HqCommand(_) => self.gone(self.mode()),
            Mode::Factory(_) => self.screen_over().is_some_and(|u| self.gone(Mode::Driving(u))),
            _ => false,
        };
        if lost {
            self.roll_back();
        }
        if let Some(t) = self.aboard()
            && !self.component_sound(t)
        {
            self.roll_back_to_foot();
        }
        let holds = match self.mode() {
            Mode::Driving(t) | Mode::HqCommand(t) => self.component_sound(t),
            Mode::Command(b) | Mode::Manual(b) => {
                self.manual_open(b)
                    && !self.building_itself(b)
                    && self.units.get(b).is_some_and(|u| u.clan == Some(self.player_clan))
            }
            _ => true,
        };
        if !holds {
            self.roll_back();
        }
    }

    /// Whether a mode's unit or building is lost: its owner word `0xfffe`.
    pub(super) fn gone(&self, mode: Mode) -> bool {
        match mode {
            Mode::Driving(t) | Mode::HqCommand(t) | Mode::Command(t) | Mode::Factory(t) | Mode::Manual(t) => {
                !self.battle.combat.targets.get(t).is_some_and(|x| x.alive)
            }
            Mode::OnFoot | Mode::GameMenu => false,
        }
    }

    /// Roll the stack back one mode (`0x10062ff0`), and on past every mode whose unit or
    /// building is gone, the record's byte `+0xc` (`0x10063115`). The bottom mode stays; false
    /// when nothing was rolled back, as when leaving a bot is refused.
    pub fn roll_back(&mut self) -> bool {
        let mut depth = self.modes.len();
        let rolled = self.roll_back_one();
        while self.modes.len() < depth && self.gone(self.mode()) {
            depth = self.modes.len();
            self.roll_back_one();
        }
        rolled
    }

    /// The stack rolled back until mode `at` is its front (`0x10062ce0`), as a push of a mode
    /// already on it does in place of pushing (`0x10062a40`).
    fn roll_back_to(&mut self, at: usize) {
        while self.modes.len() > at + 1 {
            let depth = self.modes.len();
            if !self.roll_back() || self.modes.len() >= depth {
                break;
            }
        }
    }

    /// One mode's own way back: a building's screen gives the hero back to the player.
    fn roll_back_one(&mut self) -> bool {
        if self.modes.len() <= 1 {
            return false;
        }
        match self.mode() {
            // Mode 7 → below (`0x100646b0`, `0x10064700`, `0x10064730`, `0x10064770`): the menu
            // hidden and the game going on; the driven unit's controller back, and the keyboard
            // cleared but into a command view, which clears the left button's press instead.
            Mode::GameMenu => {
                self.modes.pop();
                self.release_keys();
                return true;
            }
            // Telepresence stands above the bottom two places, which only boarding fills: it ends
            // the same whether the unit is driven or was let go by a screen over it.
            Mode::Driving(_) if self.modes.len() > 2 => return self.end_telepresence(),
            Mode::Driving(_) => return self.leave(),
            // Mode 6 → 0 (`0x100640ab`): the tower's guns back to its AI (slot 9, mask `0x20`,
            // 1, and message (6, 7, 0)) and the hero the player's again, where it stood; or
            // 6 → 2 (`0x100643b0`), the unit the guns were opened from taken again at the level
            // its record holds.
            Mode::Manual(_) => {
                self.let_go();
                self.modes.pop();
                self.hero.release_keys();
                self.take_back();
                return true;
            }
            // Mode 5 → 0 (`0x100644b0`): the hero taken back where it stands; or 5 → 2
            // (`0x10064570`), the unit the screen was opened over selected alone and taken again.
            Mode::Factory(_) => {
                self.modes.pop();
                self.hero.release_keys();
                if let Mode::Driving(u) = self.mode()
                    && !self.gone(Mode::Driving(u))
                {
                    self.select_unit_alone(u);
                }
                self.take_back();
                return true;
            }
            // Mode 3 → 1 (`0x10063ad0`): the HQ selected and taken back at auto-driver level 0
            // with the camera let go; 3 → 2 (`0x10063b40`), the same back into the telepresence
            // the view was opened from, at the level its record holds; or 3 → 4 (`0x10064880`,
            // which leaves the selection) and 3 → 3 (`0x10064900`), the command view below.
            Mode::HqCommand(_) => {
                self.modes.pop();
                self.command.leave();
                self.command.release();
                let boarded = self.modes.len() == 2;
                match self.mode() {
                    Mode::Driving(t) => {
                        self.select_unit_alone(t);
                        if boarded && let Some(robot) = self.robots.of_mut(t) {
                            robot.auto_driver = 0;
                        }
                        self.take(t, !boarded);
                    }
                    Mode::Command(b) => {
                        let at = self.battle.combat.targets.get(b).map_or(Vec3::ZERO, |x| x.position);
                        self.command.enter(at);
                    }
                    Mode::HqCommand(h) => {
                        self.select_unit_alone(h);
                        self.ride(h);
                    }
                    _ => {}
                }
                return true;
            }
            // Mode 4 → 0 (`0x10063d60`): the hero is taken back where it stands, the selection
            // cleared, and the camera let go of its bunker; or 4 → 3, back to an HQ's view
            // (`0x100647e0`); or 4 → 2 (`0x10063e90`), back to the unit whose telepresence
            // reached this bunker's pod, selected alone and taken again.
            Mode::Command(_) => {
                self.selected.clear();
                self.command.leave();
                self.command.release();
                self.hero.release_keys();
                self.modes.pop();
                match self.mode() {
                    Mode::HqCommand(h) => {
                        self.select_unit_alone(h);
                        self.ride(h);
                    }
                    Mode::Driving(u) if !self.gone(Mode::Driving(u)) => {
                        self.select_unit_alone(u);
                        self.take_back();
                    }
                    Mode::OnFoot => self.hero_taken(),
                    _ => {}
                }
                return true;
            }
            _ => {}
        }
        self.modes.pop();
        true
    }

    /// Whether the game may be saved: not in the training campaign (`+0xe6`), and only while the
    /// mission is being played, the state word at 4 (F7's two tests, `iron3d.dll:0x1007267f`, the
    /// first of them the game menu's *Save game* too; docs/14, "Quick save and quick load").
    /// Neither the menu nor a command view refuses it. A load asks for the first alone, so it can
    /// be made over the outcome's panel.
    pub fn may_save(&self) -> bool {
        let over = self.progression.as_ref().is_some_and(|p| p.progress.outcome.is_some());
        !self.training && !over
    }

    /// A play that was saved, to be played on from, its interface as the game's load leaves it
    /// (docs/17, "Loading"), with nothing held and the sounds that played started again.
    ///
    /// The one thing the game's save keeps of the stack is the bot the hero boarded from foot: the
    /// unit of its first mode-1 record, by logical id (`iron3d.dll:0x10063130`). Its load reads it
    /// back (`0x10063260`) and, the stack made afresh at mode 0, boards that bot again
    /// (`0x10062bc0` with mode 1, `0x100a357a`). So every other mode goes -- a command view,
    /// telepresence, a building's screen, the game menu, and the cockpit of a unit driven from a
    /// command view -- and a save made in a bunker's command view loads on foot in the bunker, as
    /// the let's play's Part 6 has it, while one made aboard a bot loads aboard it.
    pub fn resumed(mut self) -> Play {
        match self.aboard() {
            Some(t) => {
                self.roll_back_to(1);
                self.board_again(t);
            }
            None => self.roll_back_to_foot(),
        }
        self.release_keys();
        self.fx.sound_anew();
        self
    }

    /// The boarding a load makes (mode 0 → 1, `0x100637c0`, from `0x100a357a`) of bot `t`, which
    /// the hero rides in already: the bot selected alone with `VOICE_SELECTED_B`, for a record the
    /// load has just made is not selected (its constructor clears `+0x80`, `0x1007e271`), and taken
    /// at the auto-driver level such a record starts at, 0 in single play (`0x10074dcf`).
    fn board_again(&mut self, t: usize) {
        if self.aboard() != Some(t) {
            return;
        }
        if let Some(robot) = self.robots.of_mut(t) {
            robot.auto_driver = 0;
        }
        if !self.take(t, false) {
            return;
        }
        self.commander.units = vec![t];
        self.selected.clear();
        self.say_sound(VOICE_SELECTED_B, true);
    }

    /// The hero button (`0x10062ce0` with 0): the stack rolled back to mode 0 a mode at a
    /// time, so from an HQ's view through its cockpit to the hero put down beside it. A step
    /// that is refused, as leaving a bot over a risk area is, stops it there.
    pub fn roll_back_to_foot(&mut self) {
        while self.modes.len() > 1 {
            let depth = self.modes.len();
            if !self.roll_back() || self.modes.len() >= depth {
                break;
            }
        }
    }

    /// The unit the hero rides in: the bot boarded from on foot, mode 1 at the bottom of the
    /// stack, whatever command view or telepresence stands on it.
    pub fn aboard(&self) -> Option<usize> {
        match self.modes[..] {
            [Mode::OnFoot, Mode::Driving(t), ..] => Some(t),
            _ => None,
        }
    }

    /// Whether the hero is out of the world: aboard a bot. Only boarding detaches its object
    /// (mode 0 → 1, `0x100637ed`, docs/39, "Boarding"). A unit driven from a command view (mode
    /// 2) or a building's guns (mode 6, docs/27, "What the modes show") leave it standing in
    /// the room where it was, where it can still be struck.
    pub fn hero_away(&self) -> bool {
        self.aboard().is_some()
    }

    /// Where the hero's own behaviour reports it to the routes (docs/39, "What becomes of the
    /// hero"). On foot, or driving a unit from a bunker's view, it is where the hero stands.
    /// Aboard, it is the place the game frame gives the hero's object every frame
    /// (`iron3d.dll:0x1005ead6`–`0x1005eb39`): the boarded bot's world matrix with its y lowered
    /// by the bot record's `+0x94`, its node sphere's radius, whatever command view or
    /// telepresence stands on the bot.
    pub fn hero_place(&self) -> Vec3 {
        match self.aboard().and_then(|t| self.robots.of(t)) {
            Some(bot) => bot.walker.body.position - Vec3::new(0.0, bot.bound.1, 0.0),
            None => self.hero.walker.body.position,
        }
    }

    /// Where the hero's object stands from its own control's tick to the frame's next write,
    /// aboard: the reader that comes in between is the unit records' walk, the hero's own target
    /// list (docs/39, "What else reads the boarded hero's place"). On foot, [`Play::hero_place`].
    ///
    /// Its control is still ticked aboard, still or not (`Control.dll:0x1000bcf0`, gated only by
    /// its 1 ms step and its started byte `+0xe0`), and an object with no parent takes the
    /// parentless placement (`0x1000c27a`-`0x1000c28f` → `0x10018800`): the body is let down along
    /// world up by the mean height of its contact points over the faces the ground search finds
    /// under them (`0x100195a0`), and the object handed the result (`0x100194e7`) with no
    /// `PlaceObjectOnWorldFace`, which waits for a parent (`0x100194f8`). So x and y are the
    /// frame's, and the hero stands on the ground under them, as high over it as its contacts
    /// held it when it boarded.
    pub fn hero_set_down(&self) -> Vec3 {
        let frame = self.hero_place();
        if self.aboard().is_none() {
            return frame;
        }
        let own = self.hero.walker.body.position;
        let height = self.ground.below(own.x, own.y, own.z).map_or(0.0, |g| own.z - g.point.z);
        self.ground
            .below(frame.x, frame.y, frame.z)
            .map_or(frame, |g| Vec3::new(frame.x, frame.y, g.point.z + height))
    }

    /// The view's own unit (`+0xaec`): the one the player drives, else the one a building's
    /// screen was opened over from telepresence ([`Play::screen_over`]), else the one the hero
    /// rides in, whose place and radar the target list takes.
    pub fn driven_target(&self) -> Option<usize> {
        self.driving.as_ref().map(|d| d.target).or_else(|| self.screen_over()).or_else(|| self.aboard())
    }

    /// The logical id of the view's own unit, its record's `+0x34`: the bot the player drives,
    /// else the hero. It is the id Follow me names (docs/31, "The orders").
    pub fn driven_id(&self) -> i32 {
        self.driven_target().and_then(|t| self.units.get(t)).map_or(self.hero_id, |u| u.logical_id)
    }

    /// Mode 3 with HQ unit `t` pushed: from its cockpit (1 → 3, `0x10063a20`), from
    /// telepresence aboard it (2 → 3), from a bunker's view (4 → 3, `0x100647e0`) or from
    /// another HQ's (3 → 3, `0x10064900`). The HQ is let go to its AI and
    /// selected, and the camera is placed on it facing north and rides with it. A unit that is
    /// not an HQ is refused (`0x10062c2e`).
    ///
    /// An HQ whose view is on the stack already is rolled back to (`0x10062a40`), so Enter in
    /// telepresence begun from the HQ's own view ends the telepresence. Begun from a bunker's,
    /// the view goes on top of it, and Esc comes back to the telepresence (docs/40, "Enter in
    /// telepresence aboard an HQ").
    pub fn enter_hq_command(&mut self, t: usize) -> bool {
        if !self.is_hq(t) || !self.battle.combat.targets.get(t).is_some_and(|x| x.alive) {
            return false;
        }
        if let Some(at) = self.modes.iter().position(|m| *m == Mode::HqCommand(t)) {
            self.roll_back_to(at);
            return true;
        }
        match self.mode() {
            Mode::Driving(d) if d == t => self.let_go(),
            Mode::Command(_) | Mode::HqCommand(_) => {}
            _ => return false,
        }
        self.select_unit_alone(t);
        self.ride(t);
        self.modes.push(Mode::HqCommand(t));
        true
    }

    /// The command camera placed on unit `t` and riding with it from distance 0.
    pub(super) fn ride(&mut self, t: usize) {
        let (Some(target), Some(reach)) = (self.battle.combat.targets.get(t), self.ride_reach(t)) else {
            return;
        };
        self.command.ride(crate::command::Follow { at: target.position, reach });
    }

    /// How far back the command camera settles from HQ unit `t`: 8 × its record's `+0x98`
    /// (`0x100382e2`, [`Play::record_bound`]), 53.2 m on Mission 04's HQ.
    pub fn ride_reach(&self, t: usize) -> Option<f32> {
        self.machine(t).map(|_| crate::command::REACH_TIMES * self.record_bound(Some(t)))
    }

    /// The float a unit's record keeps at `+0x98` from its bind (`iron3d.dll:0x1007e5c8`-
    /// `0x1007e5d6`), `unit`'s or the hero's: the radius of its agent's bounding cylinder
    /// ([`crate::robot::agent_cylinder`]), half the diagonal of its joined box's end face --
    /// 1.449 m on Mission 01's hero, 6.649 on Mission 04's HQ. Three things read it: the outer
    /// camera stands off by it (`0x10038799`), an HQ's command camera rides 8 of it behind
    /// (`0x100382e2`) and the right button's ray starts it out along the view (`0x1009135e`;
    /// docs/40, "r, the unit record's `+0x98`").
    pub fn record_bound(&self, unit: Option<usize>) -> f32 {
        unit.and_then(|t| self.machine(t)).unwrap_or(&self.hero.robot).cylinder
    }

    /// The hero taken (`0x10074ff0` with 1, mask `0xfff`, word 3), as leaving a bot or a tower
    /// does and as each level does at its start (`0x100a2a3c`, `0x100a355f`, `0x100a3d9d`): its
    /// turret goes to the player and so looks ahead with its pitch value at 0.5, which on its
    /// 1.92 rad channel is 24.4° up ([`parkan_sim::turret::Rig::hand_over`], docs/30).
    pub(super) fn hero_taken(&mut self) {
        let body = &mut self.hero.robot.walker.body;
        body.lead = self.hero.robot.rig.hand_over(body.lead);
    }

    /// Whoever a building's screen, its guns or another bunker's view hands back to, once it has
    /// been rolled back from: the hero, taken where it stands (5 → 0 and 6 → 0, `0x100644ce`,
    /// `0x10064098`), or the unit driven from a command view, taken again at the level its
    /// record holds (5 → 2, 6 → 2 and 4 → 2, `0x10064593`, `0x100643c9`, `0x10063ee1`).
    fn take_back(&mut self) {
        match self.mode() {
            Mode::OnFoot => self.hero_taken(),
            Mode::Driving(u) if self.modes.len() > 2 && !self.gone(Mode::Driving(u)) => {
                self.take(u, true);
            }
            _ => {}
        }
    }

    /// The driven unit let go (`0x10074ff0` with 0), back to its AI: its held keys dropped and
    /// its command cleared. Its record keeps its level; the Wizard's words go to the AI, the
    /// sensors' among them (`0x10075131`).
    pub(super) fn let_go(&mut self) {
        if let Some(mut d) = self.driving.take()
            && let Some(robot) = self.machine_mut(d.target)
        {
            let reach = Reach::of(robot.auto_driver, robot.sensors_taken);
            crate::hero::drive_input(robot, &mut d.pilot, true, reach);
            robot.walker.body.command = [0.0; 3];
            robot.sensors_taken = false;
            // Its detection shield and its repair systems keep the state the player left them
            // in, whatever its device manager last sent.
            if let Some(power) = robot.power.as_mut() {
                power.camouflaged = d.pilot.switches.camouflage;
            }
            robot.repair_on = d.pilot.switches.repair;
            let_go(robot);
            // Back to its fire control, which the Wizard's words reset on the way: its turret looks
            // ahead until it picks its own target. The hero's guns take the player's again.
            robot.reset_fight();
            let current = self.targets.current;
            self.hero.relink(current);
            // Its movement goes back to the AI where the player had it: the orders go, and on a
            // building the escape comes.
            if !reach.ai_moves() {
                if let Some(unit) = self.robots.of_mut(d.target) {
                    clear_orders(unit);
                }
                self.escape_on_release(d.target);
            }
        }
    }

    /// Unit `t` taken by the player (`0x10074ff0` with 1) at the auto-driver level its record
    /// holds ([`Robot::auto_driver`], `0x10075027`): driven by its own input table's pilot, as
    /// far as the level reaches ([`Reach`]), with every held key let go and its walk cleared;
    /// its turret lock set at level 0 alone. Its repair system keeps the state it had, which
    /// for a unit its AI ran is what its repair decision last sent, and its detection shield
    /// its camouflage. Pushes no mode.
    pub(super) fn take(&mut self, t: usize, telepresence: bool) -> bool {
        let Some(r) = self.robots.at(t) else { return false };
        let chassis = self.robots[r].1.parts[self.robots[r].1.chassis_part].record.clone();
        let Ok(mut pilot) = crate::hero::Hero::pilot_for(&mut self.assembly, &chassis) else { return false };
        pilot.switches.repair = self.robots[r].1.repair_on;
        pilot.switches.camouflage = self.robots[r].1.power.as_ref().is_some_and(|p| p.camouflaged);
        self.hero.release_keys();
        self.robots[r].1.trail.clear();
        self.take_as_level(r);
        self.driving = Some(Driving { target: t, pilot, fire_held: false, telepresence });
        true
    }

    /// Robot `r` taken at the level its record reads (`0x10074ff0` with 1), as a take and each
    /// step of the level do: its turret lock set at level 0 alone (property 179, `0x100750fd`),
    /// the AI's drive dropped where the player moves it, and its guided guns given the player's
    /// target -- or at level 2, where the fight module aims, their own. A take at level 0 or 1
    /// writes the sensors' words the player's; one at 2 leaves them (`0x100750a2`-`0x100750b9`).
    pub(super) fn take_as_level(&mut self, r: usize) {
        let current = self.targets.current;
        let robot = &mut self.robots[r].1;
        let level = robot.auto_driver.min(2);
        robot.auto_driver = level;
        if level < 2 {
            robot.sensors_taken = true;
        }
        let reach = Reach::of(level, robot.sensors_taken);
        // Flag `0x10` off: its walker's place is where it stands, at no vertex (`0x10006860`).
        if !reach.ai_moves() {
            (robot.driven, robot.walker.drive) = (false, None);
            clear_orders(robot);
            robot.trail.put(None);
        }
        take_over(robot, reach == Reach::Whole, !reach.ai_fights());
        if reach.ai_fights() {
            robot.reset_fight();
        } else {
            robot.fire_target = None;
            robot.relink(current);
        }
    }

    /// The auto-driver level of the unit the player drives, its record's `+0x9c`, which the
    /// indicators show; the hero's is 0, as its bind and the briefing's end leave it
    /// (`0x10074dd2`, `0x1005e7f8`), and nothing steps it on foot.
    pub fn auto_driver(&self) -> u8 {
        self.driving.as_ref().and_then(|d| self.machine(d.target)).map_or(0, |r| r.auto_driver)
    }

    /// What the player's input reaches of the unit it drives ([`Reach`]): the whole hero on
    /// foot.
    pub fn reach(&self) -> Reach {
        self.driving
            .as_ref()
            .and_then(|d| self.machine(d.target))
            .map_or(Reach::Whole, |r| Reach::of(r.auto_driver, r.sensors_taken))
    }

    /// Mode 0 → 4 with the bunker that is target `t` (`0x10063ca0`): the bunker selected, the
    /// hero let go where it stands, the keys cleared, and the camera held around the bunker
    /// and placed over it facing north. A bunker already on the stack is rolled back to
    /// rather than pushed again (`0x10062a40`), which from the telepresence taken in its own
    /// view ends it.
    ///
    /// From telepresence, another bunker's pod (2 → 4, `0x10063f30`, the cell Esc takes back to
    /// the view below): the unit driven let go and the units let go of, the camera held around
    /// this bunker where it stands and not placed over it, so it is seen from where the player
    /// last left the command camera. From a bot boarded on foot the table has no way in.
    pub fn enter_command(&mut self, t: usize) {
        if let Some(at) = self.modes.iter().position(|m| *m == Mode::Command(t)) {
            self.roll_back_to(at);
            return;
        }
        if self.telepresent() {
            self.let_go();
            self.commander.units.clear();
            let at = self.battle.combat.targets.get(t).map_or(Vec3::ZERO, |x| x.position);
            self.command.hold(at);
            self.modes.push(Mode::Command(t));
            return;
        }
        if self.aboard().is_some() && matches!(self.mode(), Mode::Driving(_)) {
            return;
        }
        self.hero.release_keys();
        self.selected.clear();
        self.selected.push(t);
        let at = self.battle.combat.targets.get(t).map_or(Vec3::ZERO, |x| x.position);
        self.command.enter(at);
        self.modes.push(Mode::Command(t));
    }

    /// Whether building `t` can be taken into its manual control (`0x10033e40`, docs/27, "What
    /// `0x10033e40` refuses on a tower"): it still stands, and its first class-1 item, its
    /// turret, has life left. The commander panel's *Manual* button is grey and inert while it
    /// cannot (docs/41, "The building pages, 5 to 8").
    pub fn manual_open(&self, t: usize) -> bool {
        let Some(robot) = self.machine(t) else { return false };
        self.battle.combat.targets.get(t).is_some_and(|x| x.alive && turret_alive(robot, x))
    }

    /// Mode 6 with the tower or bunker that is target `t` (`iron3d.dll:0x10063fd0` from mode 0,
    /// `0x10064310` from telepresence, and the handlers from the command views, 3 and 4;
    /// docs/27, "What the modes show"): its manual control, which a tower's pod opens and the
    /// commander panel's *Manual* button on a bunker's or a tower's row (`0x10086256`, docs/41).
    /// It is refused while the building's first class-1 item, its turret, has no life left
    /// (`0x10033e40`), or once it is destroyed. The outer camera goes off and the hero is handed
    /// back where it stands, its keys let go, or from telepresence the unit driven is let go to
    /// its AI and the units let go of (`0x10064337`, `0x10064349`); the building's guns go to the
    /// player: its Wizard's word for the turret and guns the player's (slot 9, mask `0x20`, 3)
    /// and the take's message (6, 7, 1), so it is driven as a boarded bot is at level 0 (docs/40,
    /// "What a bunker's guns do in command mode"), from the input table the reader falls back to
    /// ([`crate::hero::DEFAULT_TABLE`]). The player's target goes to its guns. Mode 6 goes on top
    /// of the mode it came from, so Esc rolls back to the command view or the telepresence it was
    /// taken from. A building already on the stack is rolled back to. The game menu's cell into
    /// 6 is its way back to the guns it was opened over (`0x10064770`), which the menu's own
    /// rollback is.
    pub fn enter_manual(&mut self, t: usize) -> bool {
        let type_word = self.units.get(t).map_or(0, |u| u.type_word);
        if !TOWERS.contains(&type_word) && !crate::economy::BUNKERS.contains(&type_word) {
            return false;
        }
        if let Some(at) = self.modes.iter().position(|m| *m == Mode::Manual(t)) {
            self.roll_back_to(at);
            return true;
        }
        if !self.manual_open(t) {
            return false;
        }
        let Some(robot) = self.machine(t) else { return false };
        let telepresent = self.telepresent();
        if !telepresent && !matches!(self.mode(), Mode::OnFoot | Mode::Command(_) | Mode::HqCommand(_)) {
            return false;
        }
        let chassis = robot.parts[robot.chassis_part].record.clone();
        let Ok(pilot) = crate::hero::Hero::pilot_for(&mut self.assembly, &chassis) else { return false };
        if telepresent {
            self.commander.units.clear();
            self.let_go();
        }
        self.outer.off();
        self.hero.release_keys();
        let current = self.targets.current;
        let Some(robot) = self.machine_mut(t) else { return false };
        robot.wizard.clear();
        robot.auto_driver = 0;
        robot.sensors_taken = true;
        take_over(robot, true, true);
        robot.fire_target = None;
        robot.relink(current);
        self.driving = Some(Driving { target: t, pilot, fire_held: false, telepresence: false });
        self.modes.push(Mode::Manual(t));
        true
    }

    /// A game command's key going down or up in command mode (`0x10071cd0`, `0x10072740`):
    /// the camera's moves and zoom. True when the command is command mode's.
    pub fn command_key(&mut self, command: &str, down: bool) -> bool {
        use crate::command::Move;
        use parkan_formats::controls::*;
        // The cases test the view state, which the game menu leaves at 2 over a command view
        // (`0x10064650`): its keys still set and clear the camera's flags there.
        if !self.view_mode().commands() {
            return false;
        }
        let key = match command {
            CMD_JAMES_HQ_MOVE_LEFT => Move::Left,
            CMD_JAMES_HQ_MOVE_RIGHT => Move::Right,
            CMD_JAMES_HQ_MOVE_FORWARD => Move::Forward,
            CMD_JAMES_HQ_MOVE_BACKWARD => Move::Backward,
            CMD_JAMES_HQ_MOVE_UP => Move::Up,
            CMD_JAMES_HQ_MOVE_DOWN => Move::Down,
            CMD_JAMES_ZOOM_MODE => {
                if down {
                    self.command.toggle_zoom();
                }
                return true;
            }
            CMD_JAMES_BASE_ROTLEFT | CMD_JAMES_BASE_ROTRIGHT => {
                if down {
                    self.turn_ghost(command == CMD_JAMES_BASE_ROTLEFT);
                }
                return true;
            }
            _ => return false,
        };
        self.command.key(key, down);
        true
    }

    /// Command mode's camera this frame, at `now` real seconds with the cursor against
    /// `edges` (docs/40, "The camera"): held over the highest landscape or building surface,
    /// and in an HQ's view riding with the HQ where it now stands.
    pub fn command_frame(&mut self, now: f64, edges: crate::command::Edges) {
        match self.mode() {
            Mode::HqCommand(t) => {
                if let Some(at) = self.battle.combat.targets.get(t).map(|x| x.position) {
                    self.command.follow_to(at);
                }
            }
            Mode::Command(_) => {}
            _ => return,
        }
        let (_, hi) = self.ground.bounds();
        let ground = &self.ground;
        self.command
            .update(now, edges, hi[0].min(hi[1]), |x, y| ground.below(x, y, 1.0e5).map(|h| h.point.z));
    }

    /// The view's own unit: the bot the player drives or the hero rides in, or the hero.
    pub fn driven(&self) -> &Robot {
        self.driven_target().and_then(|d| self.machine(d)).unwrap_or(&self.hero.robot)
    }

    /// The unit whose guns take the player's target: the target list is the driven unit's, and
    /// `iron3d.dll:0x10091a80` hands its target to that unit's turret — the bot the player
    /// drives, else the hero.
    pub(super) fn gunner_mut(&mut self) -> &mut Robot {
        let driven = self.driving.as_ref().map(|d| d.target);
        let found = driven
            .and_then(|d| self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(t, _)| *t == d));
        match found {
            Some((_, r)) => r,
            None => &mut self.hero.robot,
        }
    }

    /// The view's own unit, to change.
    pub(super) fn driven_mut(&mut self) -> &mut Robot {
        let driven = self.driven_target();
        let found = driven
            .and_then(|d| self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(t, _)| *t == d));
        match found {
            Some((_, r)) => r,
            None => &mut self.hero.robot,
        }
    }

    /// The eye the world is drawn from: command mode's camera, the outer camera, or the driven
    /// unit's.
    pub fn eye(&self) -> crate::robot::Eye {
        // View state 4, once the hero is lost, replaces whatever view was up (`0x100a4e50`).
        if let Some(fallen) = self.fallen {
            return fallen;
        }
        let own = self.own_eye();
        if !self.outer_shows() {
            return own;
        }
        // The outer camera's line (mask `0x41a`, `0x208`) meets what a round's (`0x41e`, `0x208`)
        // does but class 2, a `WPNS` agent, which no shipped object is (docs/30, "What the outer
        // camera's line meets"): the ground, and every live target but the unit looked at.
        let unit = self.outer.unit.flatten();
        let meets = |from, to| {
            self.battle
                .combat
                .first_hit(&self.ground, unit, from, to, 0.0)
                .map(|(s, _, _)| (s.point, s.normal))
        };
        self.outer.place(&own, self.record_bound(unit), meets)
    }

    /// The driven unit's own eye, or command mode's camera: what the right button picks along.
    pub fn own_eye(&self) -> crate::robot::Eye {
        if self.view_mode().commands() {
            return self.command.eye();
        }
        self.driven().eye().unwrap_or_else(|| self.hero.eye())
    }

    /// Whether the camera the world is drawn through hangs on a unit, which alone lets a building
    /// count it inside (`Terrain.dll:0x10058ef8`-`0x10058ff9`: its parent, `IGameObject` slot 3,
    /// answering class 4). The cockpit's is a component of its unit (`Control.dll:0x10023910`, made
    /// under the control's object), and the outer camera is attached to the unit it follows
    /// (`iron3d.dll:0x100389c8`). A building's own camera, at a tower's or a bunker's guns, is made
    /// under the building, class 3 (`Control.dll:0x100238c3` tells it so); and the command view's
    /// two and the briefing's are made under the level's `+0xae0` (`iron3d.dll:0x10036db1`,
    /// `0x10031527`), the landscape (`0x100a2327`), class 1 (`Terrain.dll:0x1001f140`), which
    /// nothing moves them from: none of them counts as inside. The briefing's is the caller's to
    /// leave out.
    pub fn camera_on_a_unit(&self) -> bool {
        if self.fallen.is_some() {
            return false;
        }
        if self.outer_shows() {
            return self
                .outer
                .unit
                .flatten()
                .is_none_or(|t| self.units.get(t).is_some_and(|u| u.kind != KIND_BUILDING));
        }
        !matches!(self.view_mode(), Mode::HqCommand(_) | Mode::Command(_) | Mode::Manual(_))
    }

    /// Whether the outer camera makes the view: turned on, in the mode it was turned on in.
    pub fn outer_shows(&self) -> bool {
        self.outer.on() && self.view_mode() == self.outer_mode
    }

    /// Whether the world is drawn through the infrared: the view's flag `0x20`, which the
    /// unit's camera turns on the state rows N sends (`Control.dll:0x10023a00`) and
    /// `CCamera::Render` hands the shader component for the length of its own render
    /// (`Terrain.dll:0x10084514`-`0x1008456a`; docs/10, "The colour filter is the camera's
    /// infrared").
    pub fn infrared(&self) -> bool {
        self.driving.as_ref().map_or(self.hero.pilot.switches, |d| d.pilot.switches).infrared
    }

    /// Whether a camera at `eye` stands in a room of a building, where the rain and the snow
    /// are not drawn: the building's draw asks it of every camera inside its sphere
    /// ([`parkan_sim::solid::in_a_room`]).
    pub fn in_a_room(&self, eye: Vec3) -> bool {
        self.battle.combat.targets.iter().zip(&self.ground.solids).any(|(target, solid)| {
            solid.ground
                && solid.present
                && eye.distance_squared(target.centre) <= target.radius * target.radius
                && parkan_sim::solid::in_a_room(&target.parts, eye)
        })
    }

    /// `CMD_JAMES_OUTER_CAMERA` (`0x10072244`): in modes 0, 1 and 2, on the driven unit
    /// (`0x10038b30`).
    pub(super) fn press_outer(&mut self) {
        if !matches!(self.mode(), Mode::OnFoot | Mode::Driving(_)) {
            return;
        }
        let unit = self.driven_target();
        let flyer = self.driven().flyer;
        self.outer_mode = self.mode();
        self.outer.press(unit, flyer, self.hero.time_ms);
    }

    /// A game frame's views (`0x1007d6e0`, `0x10038720`): the zoom of every unit of the player's
    /// clan steps, and of every building of it with a camera, a tower's gun (`0x1007db30` →
    /// `0x10033417`); the outer camera moves, or is turned off when its mode is left or its unit
    /// lost, and the mouse filter takes the zoomed multiplier while the view is zoomed
    /// (`0x100a4fc0`).
    ///
    /// STAND-IN: docs/30-turrets/README.md#what-isnt-known -- how often the game frame runs, which
    /// paces the zoom's steps and the outer camera's ease: once a 60 Hz tick.
    pub(super) fn tick_views(&mut self) {
        let widest = self.hero.rig.camera_values[2];
        self.hero.zoom.step(widest);
        let player = Some(self.player_clan);
        for (t, robot) in self.robots.iter_mut().chain(self.emplacements.iter_mut()) {
            if self.units.get(*t).is_some_and(|u| u.clan == player) {
                let widest = robot.rig.camera_values[2];
                robot.zoom.step(widest);
            }
        }
        if self.outer.on() {
            let lost = self
                .outer
                .unit
                .flatten()
                .is_some_and(|t| !self.battle.combat.targets.get(t).is_some_and(|x| x.alive));
            if self.mode() != self.outer_mode || lost {
                self.outer.off();
            }
            self.outer.update(self.hero.time_ms);
        }
    }

    /// The mouse filter's multiplier, as `0x100a4fc0` hands it on at each change of view: 0.5
    /// while the driven unit's own view is zoomed, else `MOUSE_SENS` × 0.01.
    pub(super) fn sync_sensitivity(&mut self) {
        let zoomed = !self.outer_shows() && self.driven().zoom.on;
        let s = if zoomed { crate::camera::ZOOMED_SENSITIVITY } else { self.mouse_sensitivity };
        match self.driving.as_mut() {
            Some(d) => d.pilot.sensitivity = s,
            None => self.hero.pilot.sensitivity = s,
        }
    }

    /// A key or button to the unit the player drives.
    pub fn key(&mut self, scan: &str, pressed: bool) {
        if pressed && self.over() {
            return;
        }
        let reach = self.reach();
        match self.driving.as_mut() {
            Some(d) => {
                if let Some((_, robot)) =
                    self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(t, _)| *t == d.target)
                {
                    crate::hero::drive_key(robot, &mut d.pilot, scan, pressed, reach);
                }
            }
            None => self.hero.key(scan, pressed),
        }
    }

    /// Every key and button held on the unit the player drives comes up, as the game lets
    /// them go when its window is left (`stdSetApplicationState`, docs/14, "Leaving the
    /// window lets every key up").
    pub fn release_keys(&mut self) {
        let reach = self.reach();
        match self.driving.as_mut() {
            Some(d) => {
                if let Some((_, robot)) =
                    self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(t, _)| *t == d.target)
                {
                    crate::hero::drive_input(robot, &mut d.pilot, true, reach);
                }
            }
            None => self.hero.release_keys(),
        }
    }

    /// The input update of the unit the player drives.
    pub fn update_input(&mut self) {
        let reach = self.reach();
        match self.driving.as_mut() {
            Some(d) => {
                if let Some((_, robot)) =
                    self.robots.iter_mut().chain(self.emplacements.iter_mut()).find(|(t, _)| *t == d.target)
                {
                    crate::hero::drive_input(robot, &mut d.pilot, false, reach);
                }
            }
            None => self.hero.update_input(),
        }
    }

    /// Whether Enter boards target `t` (`iron3d.dll:0x10071ff8`, `0x10076d30`, docs/39,
    /// "Boarding"): a unit of the player's clan, of size class 4, whose turret still has life
    /// (the node its first class-1 component names, a fitted turret's body), less than 20 away
    /// across the ground, while the player is on foot.
    pub fn boardable(&self, t: usize) -> bool {
        let Some(u) = self.units.get(t) else { return false };
        let Some(robot) = self.robots.of(t) else { return false };
        let Some(target) = self.battle.combat.targets.get(t) else { return false };
        let turret_alive = turret_alive(robot, target);
        let near = robot.walker.body.position.truncate().distance(self.hero.walker.body.position.truncate())
            < CAPTURE_REACH;
        self.mode() == Mode::OnFoot
            && u.kind == KIND_UNIT
            && u.clan == Some(self.player_clan)
            && robot.size_class == BOARDABLE_SIZE
            && target.alive
            && turret_alive
            && near
    }

    /// Board target `t` (`0x100720e8`): the hero leaves the world, the bot is selected with
    /// `VOICE_SELECTED_B`, the player takes it at the auto-driver level its record holds -- 0
    /// unless a unit page's drive button or the Y key left it another (mode 0 → 1,
    /// `0x100637c0`, writes none) -- with every held key let go, and a flyer taken over asks
    /// for the mission's message 100.
    pub fn board(&mut self, t: usize) -> bool {
        if !self.boardable(t) || !self.take(t, false) {
            return false;
        }
        let flyer = self.robots.of(t).is_some_and(|r| r.flyer);
        self.modes.push(Mode::Driving(t));
        // The bot is selected alone, which lets a building go, and its voice says so unless it
        // was selected already (`0x1007d0a0`).
        let was = self.commander.units.contains(&t);
        self.commander.units = vec![t];
        self.selected.clear();
        if !was {
            self.say_sound(VOICE_SELECTED_B, true);
        }
        if flyer && let Some(p) = self.progression.as_mut() {
            let notices = p.progress.call(parkan_sim::progression::MESSAGE_INFO, MESSAGE_FLYER_TAKEN);
            for n in &notices {
                let says = p.say(n);
                self.says.extend(says);
            }
        }
        true
    }

    /// Telepresence (mode 4 → 2, `0x10063e90`): from command mode the player takes unit `t` at
    /// auto-driver level `level`: the selection is the unit alone, the unit taken with every
    /// held key let go, the camera let go of its bunker, and the unit's view drawn. A unit that
    /// is not the player's, cannot be boarded, or is upgrading is refused (`0x10076d30`).
    /// At level 1 the unit's AI walks it and the player has its turret and guns; at level 2
    /// the AI has it whole and the player rides along ([`Reach`], docs/40, "Telepresence").
    /// The button writes the level into the unit's record before the push (`0x1008495a`), and
    /// the record keeps it once the unit is let go.
    pub fn telepresence(&mut self, t: usize, level: u8) -> bool {
        if !self.mode().commands() || !self.can_take(t) {
            return false;
        }
        if let Some(robot) = self.robots.of_mut(t) {
            robot.auto_driver = level.min(2);
        }
        // Telepresence in it on the stack already, under its own HQ view, is rolled back to
        // (`0x10062a40`), the unit taken at the level just written.
        if let Some(at) = self.modes.iter().skip(2).position(|m| *m == Mode::Driving(t)) {
            self.roll_back_to(at + 2);
            return true;
        }
        if !self.take(t, true) {
            return false;
        }
        self.select_unit_alone(t);
        self.command.leave();
        self.modes.push(Mode::Driving(t));
        true
    }

    /// Whether unit `t` can be taken over from command mode (`0x10076d30`, docs/39): the
    /// player's live unit with a turret whose node lives, not upgrading. Unlike boarding, any
    /// size will do.
    pub fn can_take(&self, t: usize) -> bool {
        let Some(u) = self.units.get(t) else { return false };
        let Some(robot) = self.robots.of(t) else { return false };
        let Some(target) = self.battle.combat.targets.get(t) else { return false };
        u.kind == KIND_UNIT
            && u.clan == Some(self.player_clan)
            && target.alive
            && turret_alive(robot, target)
            && !matches!(robot.behaviour.task(), Task::Upgrade { .. })
    }

    /// Mode 2 → 4 (`0x10063f30`): the unit let go, the selection cleared, and the camera held
    /// around its bunker again where the player left it; or 2 → 3 (`0x10063bf0`), the selection
    /// left as it is and the camera placed on the HQ again and pulled back out from it.
    fn end_telepresence(&mut self) -> bool {
        self.let_go();
        if matches!(self.mode(), Mode::Driving(_)) {
            self.modes.pop();
        }
        match self.mode() {
            Mode::Command(b) => {
                self.clear_selection();
                let at = self.battle.combat.targets.get(b).map_or(Vec3::ZERO, |x| x.position);
                self.command.hold(at);
            }
            Mode::HqCommand(h) => self.ride(h),
            _ => {}
        }
        true
    }

    /// Leave the boarded bot (`0x10063350`, `0x100638c0`, docs/39, "Leaving"): the first of
    /// eight places about it, both node spheres' radii out, with landscape under it that is not
    /// water, and for a flyer less than 10 below it, takes the hero 8 above the highest surface
    /// there, heading as [`leave_yaw`] reads. With none, "Risk area! Landing impossible." and the
    /// player stays aboard.
    pub fn leave(&mut self) -> bool {
        let Some(d) = self.driving.as_ref() else { return false };
        let t = d.target;
        let Some(robot) = self.robots.of(t) else { return false };
        let at = robot.walker.body.position;
        let r = robot.bound.1 + self.hero.bound.1;
        let flyer = robot.flyer;
        let place = if self.component_sound(t) {
            (0..LEAVE_PLACES).find_map(|i| {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let p = at + Vec3::new(a.cos(), a.sin(), 0.0) * r;
                let face = self.ground.query(Vec3::new(p.x, p.y, at.z), false)?;
                let land = self.ground.land.faces.get(face.face?)?;
                let wet = land.is_water() || land.flags & FLAGS_LIQUID_BED_BIT != 0;
                if wet || (flyer && at.z - face.point.z >= LEAVE_FLYER_HEIGHT) {
                    return None;
                }
                Some(p)
            })
        } else {
            // A bot the component test refuses -- gone, or its turret's body at no life -- puts
            // the hero at (x − 1, y − 1), untested (`0x100634ad`).
            Some(at - Vec3::new(1.0, 1.0, 0.0))
        };
        let Some(place) = place else {
            if let Some(text) =
                self.progression.as_ref().and_then(|p| p.strings.get(&STRING_RISK_AREA)).cloned()
            {
                self.says.push(Say::Text(crate::progress::Sender::System, text));
            }
            self.say_sound(VOICE_RISK_AREA, true);
            self.risk_area_ms = Some(self.hero.time_ms);
            return false;
        };
        let top = self.ground.below(place.x, place.y, 10_000.0).map_or(place.z, |h| h.point.z);
        let yaw = leave_yaw(place, at);
        self.let_go();
        self.hero_taken();
        if let Some(at) = self.modes.iter().rposition(|m| *m == Mode::Driving(t)) {
            self.modes.truncate(at);
        }
        self.hero.walker.body.velocity = [0.0; 3];
        self.place_hero(Vec3::new(place.x, place.y, top + LEAVE_DROP), yaw);
        self.hero.release_keys();
        true
    }

    /// Enter (`CMD_ENTER_STATE`, `0x10071f08`). On foot, a neutral unit is captured and then,
    /// as one of the player's own is, boarded if the hero can board it (`0x100720e8`). Aboard
    /// an HQ, or in telepresence aboard one, it opens the HQ's command view (`0x100720f2`,
    /// `0x10071f43`); aboard any other bot it does nothing.
    pub(super) fn enter_or_board(&mut self) -> bool {
        match self.mode() {
            Mode::OnFoot => {}
            Mode::Driving(t) => return self.enter_hq_command(t),
            _ => return false,
        }
        let captured = self.enter();
        let Some(t) = self.targets.current else { return captured };
        self.board(t) || captured
    }

    /// Whether unit `t`'s record carries `+0xa2`, which the pod's opening asks
    /// (`iron3d.dll:0x1006268b`): the player drives it, at level 0 or 1. A take sets it at those
    /// levels and clears it at level 2 (`0x100750c9`, `0x10075092`), and letting go clears it
    /// (`0x10075148`; docs/40, "Telepresence: mode 2").
    pub fn player_drives(&self, t: usize) -> bool {
        self.driving.as_ref().is_some_and(|d| d.target == t)
            && self.robots.of(t).is_some_and(|r| r.auto_driver < 2)
    }

    /// Mode 5 with building `t` pushed, its screen: a plant's, the factory screen, or a research
    /// centre's, the research page (docs/27, "What the modes show"). From on foot (`0x10064430`)
    /// the hero is let go where it stands. From telepresence (`0x10064520`) the unit driven is
    /// let go to its AI and stays the view's own unit, as nothing there writes `+0xaec`, so the
    /// screen goes over its view ([`Play::screen_over`]). Either way the outer camera goes off.
    /// From any other mode the table has no way in.
    pub(super) fn open_screen(&mut self, t: usize) -> bool {
        match self.mode() {
            Mode::OnFoot => self.hero.release_keys(),
            Mode::Driving(_) if self.telepresent() => self.let_go(),
            _ => return false,
        }
        self.outer.off();
        self.modes.push(Mode::Factory(t));
        true
    }

    /// Whether the front of the stack is a unit driven from a command view, mode 2: a
    /// [`Mode::Driving`] above the bottom two places, which only boarding fills.
    pub(super) fn telepresent(&self) -> bool {
        matches!(self.mode(), Mode::Driving(_)) && self.driving.as_ref().is_some_and(|d| d.telepresence)
    }

    /// The unit a building's screen was opened over from telepresence, the view's own unit
    /// still (`0x10064520` writes no `+0xaec`): the [`Mode::Driving`] under the screen.
    pub fn screen_over(&self) -> Option<usize> {
        match self.modes[..] {
            [_, _, .., Mode::Driving(u), Mode::Factory(_)] => Some(u),
            _ => None,
        }
    }
}

/// A unit handed to the player (`iron3d.dll:0x10074ff0`): its turret lock, property 179, is
/// set at auto-driver level 0 (`0x100750fd`) and clear otherwise (docs/30, "The hull follows
/// the turret"). `turret` says whether the take gives the player its turret, as levels 0 and 1
/// do and 2 does not: the turret then looks ahead with its pitch value at 0.5, and the setter
/// that tells it so is what moves the lead ([`parkan_sim::turret::Rig::hand_over`]). The AI's
/// aiming never reached the lead (`0x1002874d` writes past the setter), so a turret that was
/// tracing a point hands the lead that point's world x, and the hull swings by it.
fn take_over(robot: &mut Robot, lock: bool, turret: bool) {
    robot.rig.traced = None;
    if turret {
        robot.walker.body.lead = robot.rig.hand_over(robot.walker.body.lead);
    }
    robot.walker.body.turret_lock = lock;
}

/// A unit let go (control message 7 with 0, `Control.dll:0x10031a38`): the turret lock is off,
/// and nothing in the message writes the spin (`0x10031a58` clears the strafe angle alone). The
/// same message sets the Wizard's mode to 0, so it follows from its next takt (`Wizard.dll:
/// 0x10003c4a`), and with its points cleared by the take it holds: a segment from the hull's own
/// forward axis to itself, whose spin is 0 (`0x10002ee1`-`0x10002f2d`, `0x100034c0`). So what
/// the unit keeps is the last step's spin for as long as its next takt takes, and the engine,
/// whose let-go runs between the takts, writes that 0 itself.
fn let_go(robot: &mut Robot) {
    let body = &mut robot.walker.body;
    body.turret_lock = false;
    body.spin_set = [0.0; 3];
}
