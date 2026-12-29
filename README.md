# openparkan

**Play *Parkan: Iron Strategy* on Windows, macOS and Linux.**

[![The view from a warbot's cockpit in openparkan: its laser shoots down a flying enemy](docs/images/mission-03.webp)](https://www.youtube.com/watch?v=bGwK2FscSi0)

openparkan is a new engine for *Parkan: Iron Strategy*, the 2001 game by Nikita in which you fight
on foot, drive warbots and command a base. It plays the game from your own copy of it.

**It is playable.** The first two campaigns, the training and *Tricky Tellus*, are ready to play,
with saved games, fullscreen and keys you can change. The other four start too, and are still being
tested. **[Watch a mission being played](https://www.youtube.com/watch?v=bGwK2FscSi0)** (YouTube).

## Download

This is the second alpha, **0.1.0-alpha.2**. Saved games from the first one do not load in it; the
missions you have won, your settings and your designs are kept.

| | Download | The first time you open it |
|---|---|---|
| **Windows** 10 or later | **[openparkan for Windows](https://github.com/dragonee/openparkan/releases/download/v0.1.0-alpha.2/openparkan-0.1.0-alpha.2-windows-x86_64.zip)** | Unpack it and open `openparkan.exe`. If Windows says it protected your PC: *More info*, *Run anyway*. |
| **macOS** 11 or later | **[openparkan for macOS](https://github.com/dragonee/openparkan/releases/download/v0.1.0-alpha.2/openparkan-0.1.0-alpha.2-macos.zip)** | Unpack it and open `openparkan`. macOS refuses once: go to *System Settings → Privacy & Security* and press *Open Anyway*. |
| **Linux** x86-64, Ubuntu 22.04 or as new | **[openparkan for Linux](https://github.com/dragonee/openparkan/releases/download/v0.1.0-alpha.2/openparkan-0.1.0-alpha.2-linux-x86_64.AppImage)** | Allow it to run (*Properties → Permissions*, or `chmod +x`) and open it. |

What has changed, and other versions, are on the
[releases page](https://github.com/dragonee/openparkan/releases).

**You need the game too**, from [Steam](https://store.steampowered.com/app/953820) or
[GOG](https://www.gog.com/game/parkan_iron_strategy). openparkan looks for it in the stores'
folders. If it does not find it, it asks for the game's folder, the one with `iron_3d.exe` in it,
and remembers it. The stores sell the game for Windows: on a Mac or Linux copy the folder over from
a Windows computer, or on Linux let Steam install it with Proton.

## The first minutes

In the menu choose *Start*, *Campaigns* and the first campaign: its four missions teach the game.

| | |
|---|---|
| Walk, look and fire | `W` `A` `S` `D`, the mouse and its left button |
| Take a warbot, or get into one of yours | `Enter`, close to it and with it as your target |
| Every key, in the game | `F1` |
| Save and load | `F7` and `F8`; not in the training |
| Fullscreen | `Alt+Enter` |

[CONTROLS.md](CONTROLS.md) has every key, and how to change them.

## Testing the alpha

Thank you for trying it. This helps the most:

- **Play the first two campaigns to the end**, and tell us where you get stuck.
- **Try it on what we have not got:** an older or slower computer, a copy from GOG or from a disc, a
  game in another language. Only the English Steam version has been tested.
- **Compare it with the original**, if you remember it. Not everything looks or behaves the same yet.

**[Report a problem](https://github.com/dragonee/openparkan/issues/new/choose)** with the version,
which is in the corner of the main menu, and the file `openparkan.log`. The form says where to find
it on your system, and after a crash openparkan offers to show it to you.

Before you report, see [what is known to be missing](packaging/release-notes.md#what-is-missing) and
[what to do if you cannot win a mission](packaging/release-notes.md#if-you-cannot-win-a-mission).

## For coders

The engine is a Rust workspace in [`engine/`](engine/README.md), on wgpu and winit. With
[Rust](https://rustup.rs) and a copy of the game:

```bash
cd engine
cargo run --release -p parkan          # the main menu, and the missions from there
```

- **[engine/README.md](engine/README.md)** has the state of every mission, how to run and test the
  engine, and how a release is made; [engine/STAND-INS.md](engine/STAND-INS.md) has where it still
  guesses at the game.
- **[docs/](docs/README.md)** has the game's formats and behaviour written down, and the Python
  toolkit that reads its files and checks every claim made there.
- **[OPEN-QUESTIONS.md](OPEN-QUESTIONS.md)** has what nobody knows yet.

## About the project

- None of the game's files are in this repository, and none of its code. How that line is kept is in
  [09-method.md](docs/09-method.md).
- All of it was made with AI tools, and the quality of the code may vary.
- It does not aim, at this stage, to be a replica of the original in everything.

Thanks to those who deciphered parts of the game before this project and published what they found:
[valentineus/fparkan](https://github.com/valentineus/fparkan), an engine of its own in Rust whose
format reference [answered questions this project could not](docs/README.md#what-is-owed-to-others),
and [AlexKimov/parkan-file-formats](https://github.com/AlexKimov/parkan-file-formats), templates and
scripts for the game's files and for those of the first *Parkan*.

## Licence

Copyright (C) 2026 Michał Moroz. This program is free software: you can
redistribute it and/or modify it under the terms of the GNU General Public
License as published by the Free Software Foundation, either version 3 of the
License, or (at your option) any later version — the terms are in
[LICENSE](LICENSE). It is distributed in the hope that it will be useful, but
WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
FITNESS FOR A PARTICULAR PURPOSE.

The game's data files are not covered and are not included; you need your own
copy of the game.
