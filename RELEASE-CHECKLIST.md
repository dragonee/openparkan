# Release checklist: the alphas

**Published on 2026-12-13 as
[v0.1.0-alpha.1](https://github.com/dragonee/openparkan/releases/tag/v0.1.0-alpha.1).** Compiled and
worked the same day, in six packages that are all on `main`. A ticked line under *Done* is in the
engine and tested there. What is left wants a person or another computer.
What is not known about the game itself is in [OPEN-QUESTIONS.md](OPEN-QUESTIONS.md).

**The second, [v0.1.0-alpha.2](https://github.com/dragonee/openparkan/releases/tag/v0.1.0-alpha.2),
was published on 2026-12-23.** Its macOS build waited an hour for a runner: GitHub gave up four times
for want of a free one, and `gh run rerun RUN --failed` each time started that build alone again.
Before it was published the Linux package played half a minute of Mission 01 in an Ubuntu 22.04
container and the macOS one the same on Apple silicon, neither in a window. Its Windows package and
the Intel half of its macOS one have not been run. What is under *Left* below stands for it too.

**The third, [v0.1.0-alpha.3](https://github.com/dragonee/openparkan/releases/tag/v0.1.0-alpha.3),
was published on 2026-12-31.** All three packages were built at the first try, its macOS tests ten
minutes late for want of a runner. Before it was published the macOS package drew the main menu and
played the first 15 seconds of Mission 01 on Apple silicon, and the Linux one played the same in an
Ubuntu 22.04 container with no window. That container ran on Apple silicon, where the AppImage does not
start until the three bytes that mark it as one, 8 to 10 of the file, are cleared in a copy. Its
Windows package and the Intel half of its macOS one are not known to have been run. What is under
*Left* stands for it too.

## The release

- [x] **Built** from the tag by the release workflow, its tests first, all three packages at the first
  try.
- [x] **The Windows package**, opened and run on Windows by hand.
- [x] **Published**, and the download links in [README.md](README.md) lead to it.

## Left

- [ ] **The Linux package on a desktop.** It has played two missions in an Ubuntu 22.04 container with
  no window. Nobody has seen it draw.
- [ ] **The macOS package from a browser's download**, with the warning macOS gives then, and on an
  Intel Mac. The same file runs in a window on an M5 Pro.
- [ ] **By hand, in a window:** the list [below](#to-try-by-hand).
- [ ] **A playthrough from a package.** The training campaign and *Tricky Tellus*, start to finish.
- [ ] **A GOG copy.** The release notes say it has not been tried. Better to try it.
- [ ] **A weak computer.** On an M5 Pro the slowest mission takes 11 to 13 ms a frame
  ([engine/README.md](engine/README.md)). An old integrated GPU would give minimum specs.

## Done

- [x] **Fullscreen.** Alt+Enter, F11 on Windows and Linux, Ctrl+Cmd+F on a Mac, and a row of the
  *Video options*; kept between runs. The first run opens in a window. Run on macOS alone.
- [x] **A keyboard map.** [CONTROLS.md](CONTROLS.md), and F1 in a mission.
- [x] **Rebinding.** *Customize controls*, and `keys.man` in the player's own folder.
- [x] **Keys a laptop or a Mac lacks.** `=`, `-`, Backspace and `/` for the speed, X for the turret
  lock, K and O for the quick save and load.
- [x] **Saving and loading.** F7, six named slots, F8, the menus' *Load game* and L after a loss,
  all in files. This was to wait for a later release.
- [x] **A win is kept** as the mission is won, however the program ends.
- [x] **Crash reports.** `openparkan.log`, a dialog that says where it is, and words for what else
  can fail.
- [x] **The version**, in the main menu, the log and `--version`.
- [x] **Tests in CI**, on every push and before a release is built. The first run, on 2026-12-13,
  passed on Windows, macOS and Linux.
- [x] **The six missions never played** are each brought to their win by a test, with the hero kept
  alive: nothing on the way is missing, and how hard they are is not known. Every mission is also
  played by a hand that never rests, which found a crash in the first two campaigns, now fixed.
- [x] **The release page.** One scope on every page, the known issues, a way past a mission that
  cannot be won, and a form to report with.
- [x] **F1** opens the help screen: the mission, the keys and every message so far.
- [x] **Leaving the window** pauses the mission.

## To try by hand

None of this is known to have been done by a person yet. From `engine/`, `cargo run --release -p parkan`.

1. **The mouse in fullscreen.** With a second monitor connected, take Mission 03's bunker by its pod
   and push the cursor at each edge: the camera turns, and the cursor, the menu bar and the Dock
   stay out of it. On foot, hold W and press Alt+Enter: the hero stops, and the mouse still turns him.
2. **Saving.** On campaign 3's second mission press F7, let a factory make a unit, press F8: the unit
   is gone and nothing stale is left on the panels. F3, *Save game*, click a slot twice, type a name
   with K and O in it, press Enter. Quit, start again, and load it from the main menu.
3. **A win.** Win a mission, close the window with its button and start again: the next one is open.
4. **Keys.** Give *Move forward* another key in *Customize controls*, and play with it. In a bunker's
   command view press Alt with W, C, B, R and P. Then take the defaults back.
5. **Leaving.** In a briefing and in a mission, go to another window for 20 seconds and come back,
   and minimise the window for 15: all goes on from where it was, and the click that comes back is no
   shot and no order.
6. **The sound that repeats.** Stand still on Mission 01 for a minute. There should be the radar's
   ping, the music, an ambient sound now and then and, since 2026-12-18, the hero's breath, quiet and
   slow, as the game plays it. A loud breath would be the old fault.
7. **The crash dialog.** `target/release/parkan --panic frame > out.txt 2>&1`: the window goes and a
   dialog names the log. On Windows the same from the package, whose log should name functions such
   as `parkan::main`.
8. **The wingman menu.** On Mission 01 take a warbot, press `~` and then Esc twice: the orders close,
   and then the game menu opens.

## Can wait

- [ ] Mouse and controller settings, the game's *Tune up controls*.
- [ ] Signed builds for Windows and macOS.
- [ ] The visual differences open in [feedback.md](playthrough-feedback/feedback.md).
- [x] Shadows under units. In since 2026-12-18.
- [x] The single missions' enemies building towers and defending their base. In since 2026-12-18.
