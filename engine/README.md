# engine

A Rust engine for *Parkan: Iron Strategy* that reads the game's own install. It plays the training campaign
and *Tricky Tellus*, in the cockpit and from the commander's map.

| to find | read |
|---|---|
| every flag and option, and what happens when something goes wrong | [RUNNING.md](RUNNING.md) |
| every key, for a player | [CONTROLS.md](../CONTROLS.md) |
| where the engine guesses at the game, or departs from it on purpose | [STAND-INS.md](STAND-INS.md) |
| what each milestone brought in, M0 to M20 | [MILESTONES.md](MILESTONES.md) |
| how the game works: the source of truth | [docs/](../docs/README.md) |
| the research notes of Phase R | `design/` |

It is one workspace of five crates, on wgpu, winit, glam and kira: `parkan-formats` reads the game's files,
`parkan-sim` has its rules, `parkan-render` draws, `parkan-world` joins the three, and `parkan` is the program.

## Campaign missions

The game ships twenty campaign missions over six campaigns. Each has one of three states here:

- **Playable**: the first two campaigns, the training campaign and *Tricky Tellus*. They are what the alphas
  are for.
- **In testing**: the mission loads, briefs and runs as those do, but is not promised. It may not be
  possible to win.
- **Untested by a person**: nobody has played it through here. A test brings each of those six to its win
  with the hero kept alive, so nothing on the way there is missing from the engine, and how hard they are is
  not known ([34-progression](../docs/34-progression/)).

*Done* is how much of what that mission asks for is in.

| campaign | mission | done | status |
|---|---|---|---|
| **C00** *Tara. The Home Base* | M01 *Line of Fire* | 90% | Playable |
| | M02 *The Constructor* | 80% | Playable |
| | M03 *The Field Base* | 70% | Playable |
| | M04 *Teleport* | 60% | Playable |
| **C01** *Tricky Tellus* | M01 *The Prologue* | 30% | Playable |
| | M02 *The Arrival* | 30% | Playable |
| | M03 *Outflanking Maneuver* | 30% | Playable |
| | M04 *Unstable Equilibrium* | 30% | Playable |
| **C02** *The Alari Gorge* | M01 *The Iron Monster* | 30% | In testing |
| | M02 *Ballen's Crossing* | 30% | In testing |
| | M03 *The Lost Key* | 30% | In testing |
| | M04 *The Last Bastion* | 30% | In testing |
| **C03** *The Flame of Logy* | M01 *The Silver Eye* | 30% | In testing |
| | M02 *The Convoy* | 30% | In testing |
| | M03 *Interception* | — | Untested by a person; a test wins it, and loses it as its script has it |
| | M04 *Foggy Island* | — | Untested by a person; a test wins it |
| **C04** *The Labyrinths of Timango* | M01 *Brute Force* | — | Untested by a person; a test wins it at each level |
| | M02 *The Dead City* | — | Untested by a person; a test wins it |
| **C05** *The Black Tower of Laks* | M01 *The Last Gate* | — | Untested by a person; a test wins it, and loses it as its script has it |
| | M02 *The Epilogue* | — | Untested by a person; its briefing, which is all of it, plays to its end |

Campaign and mission titles are the game's own, out of each campaign's `descr` and each mission's
`data.tma`; `uv run openparkan missions` lists them from the install.

## Running it

You need [Rust](https://rustup.rs) and a copy of the game.

```
cd engine
cargo run --release -p parkan                     # the main menu, and the missions from there
cargo run --release -p parkan -- --all-missions   # the same with every campaign and mission open
cargo run --release -p parkan -- --mission MISSIONS/CAMPAIGN/CAMPAIGN.00/Mission.01   # one mission, in the hero's cockpit
cargo run --release -p parkan -- --screenshot m1.png   # one frame to a PNG, no window
```

| flag | what it does |
|---|---|
| `--skip-briefing` | starts a mission in the cockpit |
| `--level easy`, `medium` or `hard` | plays at that level |
| `--load SLOT` | starts with the save in that slot, 1 to 7 |
| `--fullscreen`, `--windowed` | open the window so for this one run |

[RUNNING.md](RUNNING.md) has the rest, and [what to look at](RUNNING.md#when-something-goes-wrong) when
something goes wrong.

### Where the game is looked for

The install is the first of these:

1. the folder `--game DIR` names, and then no other;
2. the folder `PARKAN_DIR` names;
3. the folder the player chose before;
4. one beside the program or this repository;
5. any in the libraries of Steam, on every disk its `libraryfolders.vdf` names, or in GOG's folders.

With none, the menus ask for it in the system's own dialogs, and take a folder above the install or inside it
as well. A run with no menus, or one worked by `--keys`, stops with an error instead. `--choose-game` asks
again.

### Where your own files go

The engine never writes into the install, which need not be writable, unless `--save-to-game` is given. What
the game writes there goes to the player's own folder, `openparkan`:

| system | the folder is in |
|---|---|
| macOS | `~/Library/Application Support` |
| Windows | `%APPDATA%` |
| elsewhere | `$XDG_DATA_HOME`, or `~/.local/share` |

`PARKAN_USER_DIR` names another place for it. Inside it a file keeps the path the game gives it in the
install, so a design is `units/<name>.dat` in both.

| file | what it keeps |
|---|---|
| `game-folder.txt` | the install the player chose |
| `Iron_3D.ini` | the level, the volumes, the CD's switch, and the window |
| `keys.man` | the player's own keys |
| `MISSIONS/dispatcher.ini` | the missions won |
| `SAVE/slot1.sav` to `slot7.sav` | saved games |
| `units/<name>.dat` | saved designs |
| `openparkan.log`, `openparkan.previous.log` | the last run in a window, and the one before |

## Checks

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                 # synthetic bytes only
cargo test --workspace -- --ignored    # against the install
cargo test --release -p parkan-world --test install saves:: -- --ignored   # the saves, played on for whole minutes
cargo test --release -p parkan-world --test install smoke:: -- --ignored   # every mission played by a hand that never rests, in a minute or two
cargo build --release -p parkan-world && uv run openparkan golden
```

`.github/workflows/tests.yml` runs the first three on every push to `main` and every pull request, with the
Python toolkit's `uv run pytest` and `uv run ruff check openparkan/`; a newer push stops the runs of the one
before. It has no game, so the rest are for whoever has one. The tests run on Windows, macOS and Linux, with
the Rust the packages are built with. The lints read the code as each of the three compiles it, with the
oldest Rust that will do, the `rust-version` of `Cargo.toml`: a newer clippy may find what this one does not.

### Tiers, by what the tests cost

`suite.py` runs the tests that need a game in tiers:

| `python3 engine/suite.py …` | what it runs | time |
|---|---|---:|
| `quick` | unit tests, and every install test under 5 s | ~20 s |
| `changed` | `quick`, over the crates a change since `main` reaches | |
| `slow` | the other install tests, over 5 s | ~2.5 min |
| `winnable` | the missions played to their end | ~8 min |
| `full` | all of it, as `-- --include-ignored` | |
| `time` | every test's own time, which the tiers are cut by | |

- **`winnable`** is run by no other tier but `full`, whatever the filter. A round's agents never run it; its
  coordinator runs it once, after every branch has landed (`.claude/commands/round.md`).
- **`changed`** reads the crates' dependencies as cargo does. A change to `parkan-render` or the program
  tests those two and leaves `parkan-world`'s install tests alone; a change elsewhere, docs and these pages
  among them, tests nothing.
- **`time`** writes to `.cache/test-times.tsv`, which git ignores, as the times are this machine's. Until it
  has run, `saves::`, `smoke::` and `winnable::` stand in for the slow list.

The tiers are there because a few tests cost nearly everything. On 2026-12-17 the 434 install tests' own
times came to 2431 s, and 73 of them held 2215 s of it: those that play whole missions, `saves::`, `smoke::`
and `winnable::`, and a few in `base::` and `campaign::` that wait out a research or a build. The other 361
came to 215 s. With the unit tests, `quick` runs in 17 s on 18 threads and 40 s on four.

One test bounds the whole suite. `winnable::c04_m02_is_won_by_the_flyers_…` plays 6558 s of the mission,
1 h 49 min, in 460 s (540 s until a unit's `.dat` was read once), while everything else is done in two
minutes. On 2026-12-18 the 13 `winnable::` tests ran in 476 s and peaked at 4.9 GB, and the other 63 slow
tests beside them in 149 s and 2.3 GB.

### The golden check

`openparkan golden` dumps every file the engine reads through both the Python readers and `parkan-dump`, and
compares the two within 1e-5. It has grown with the milestones:

| from | what it compares |
|---|---|
| M0 | every archive in the install, Mission 01's `data.tma`, `Material.lib`, Tut_1's `Land.msh`, the textures its ground names, Mission 01's assembly (every object's parts and their poses) and the 19 meshes they use |
| M3 | every controller and control point list, archive by archive, and the three input tables |
| M4 | every damage table, explosion and effect |
| M5 | every mission's atmosphere, both RsLi archives and the game font |
| M6 | the key bindings, every `.cfg`, the text and interface string tables, each mission's objectives, messages and ambient sound resolved, and every behaviour script, its formulas and `varset.var`: 448 dumps |
| M14 | every map's `Land.map` |

## How fast it runs

```
cargo run --release -p parkan -- --frames 5 --skip-briefing --mouse 6,0 --size 1920x1080 \
    --mission MISSIONS/CAMPAIGN/CAMPAIGN.01/Mission.03
```

`--frames SECONDS` plays a mission for so long with no window and no sound, and draws each frame into a
picture of `--size`, as the window would. It prints the median, what 99 frames in 100 are within, and the
worst: of a whole frame, of the processor's part of it, and of the graphics card's after that. The first
second is left out, as it makes the pipelines. `--mouse 6,0` turns the hero round, so every side of the place
is drawn. In the window `--trace` prints every second how far apart its frames were, and how long each was at
work, less its wait for the screen.

These were measured on 13 December 2026 on an Apple M5 Pro with 20 graphics cores, through Metal on macOS 27,
the hero turning where the mission starts. Each line is the best of three runs, with a sixth to a third of
the processor taken by other work. Slowest and fastest are by a second of each of the twenty.

| mission | picture | a frame, median | 99 in 100 within | worst | the processor, then the card |
|---|---|---:|---:|---:|---|
| C01 M03, the slowest | 1280 × 720 | 12.7 ms | 18.5 ms | 20.7 ms | 7.1 + 5.5 ms |
| | 1920 × 1080 | 12.2 ms | 18.0 ms | 19.9 ms | 6.7 + 5.5 ms |
| | 2560 × 1440 | 10.9 ms | 12.8 ms | 14.2 ms | 5.8 + 5.3 ms |
| C00 M01 | 1280 × 720 | 9.5 ms | 14.9 ms | 16.4 ms | 5.1 + 4.3 ms |
| | 1920 × 1080 | 9.4 ms | 14.1 ms | 15.9 ms | 4.9 + 4.4 ms |
| | 2560 × 1440 | 8.8 ms | 12.8 ms | 14.5 ms | 4.4 + 4.4 ms |
| C05 M02, the fastest | 1280 × 720 | 2.1 ms | 3.7 ms | 6.0 ms | 1.2 + 0.9 ms |
| | 2560 × 1440 | 2.6 ms | 5.7 ms | 7.5 ms | 1.2 + 1.3 ms |

A window has the processor on one frame while the card is on the one before, so there a frame
takes nearer the longer of the two than their sum: C00 M01 fullscreen, 2560 × 1440 on a monitor
of 120 Hz, drew 120 a second by `--trace`. The picture's size hardly counts: what is slow is the
number of things drawn, and not the pixels. With the machine busy building the same frames took
twice as long and more. No other card has been measured.

About half of the processor's part is `queue.write_buffer`, by a profile of C03 M02: each shown
instance's place and each played material is written by a call of its own, and every call makes a
buffer to copy from and frees it. One write for all of them would be the first thing to try.

## Releases

A release is made by a tag and by nothing else; a push is only tested.

```
git tag v0.1.0-alpha.2 && git push origin v0.1.0-alpha.2
```

1. **Before the tag**, change the version in the download links in the project's [README.md](../README.md).
   They work from the moment the draft is published.
2. `.github/workflows/release.yml` runs the same checks as a push does ([Checks](#checks)), and stops if one
   fails.
3. It builds the three packages and leaves them as a draft on the releases page, under
   `packaging/release-notes.md`, for somebody to read over and publish. A tag with a dash in it makes a
   pre-release.

Each package has its script, which runs outside the workflow too and writes to `dist/`. The version it is
given, the tag's, is what the program says it is with `--version` and in the corner of its main menu. Built
without one, it says that it is *from source*, and at which commit where git can tell.

| | |
|---|---|
| `packaging/windows.sh` | a zip of the program, its C runtime built in, and of `parkan.pdb`, which names its functions in a crash's backtrace |
| `packaging/macos.sh` | a zip of `openparkan.app` for Apple silicon and Intel both. It is not signed with an Apple developer account, so a player has to let it through once |
| `packaging/linux.sh` | an AppImage: one file, with nothing to install, which unlike a Flatpak can read a Steam library wherever it is. Run in Ubuntu 22.04, the oldest system it then opens on |
