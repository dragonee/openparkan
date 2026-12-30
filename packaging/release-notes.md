<!-- A paragraph is one line here: the releases page keeps every line break. -->
openparkan plays **Parkan: Iron Strategy** from your own copy of the game. It has none of the game in it: you need the game too, which [Steam](https://store.steampowered.com/app/953820) and [GOG](https://www.gog.com/game/parkan_iron_strategy) sell.

| | |
|---|---|
| **Windows** 10 or later | `openparkan-…-windows-x86_64.zip` — unpack it and open `openparkan.exe`. If Windows says it protected your PC: *More info*, *Run anyway*. |
| **macOS** 11 or later | `openparkan-…-macos.zip` — unpack it and open `openparkan`. The first time macOS refuses: go to *System Settings → Privacy & Security* and press *Open Anyway*. |
| **Linux** x86-64, Ubuntu 22.04 or as new | `openparkan-…-linux-x86_64.AppImage` — allow it to run (*Properties → Permissions*, or `chmod +x`) and open it. |

**Where the game is.** openparkan looks in Steam's and GOG's folders. If it does not find the game it asks for its folder — the one with `iron_3d.exe` in it — and remembers it.

On a Mac or Linux, where the stores do not install it as it is for Windows: copy the folder over from a Windows computer, or in Steam on Linux turn on Proton for the game and install it.

## What is new since alpha.2

**Your saved games from alpha.1 and alpha.2 do not load in this version.** The missions you have won, your settings, your keys and your warbot designs are kept.

- **Enemies fight more as they do in the original.** Gun towers hold their fire until you are in their range. A unit that is hit calls others of its clan to help. Warbots, animals and flyers turn, aim and choose their targets by the original's rules.
- **Builders** finish an upgrade once they have begun it, fetch the ore for each building, and find minerals. They no longer drive to and fro in front of a mine for minutes. A builder needs its beam: shoot the beam off and it cannot build.
- **A damaged building works more slowly.** Shoot at a factory and it takes longer to make each warbot.
- **In command mode** the building you select, or point at, is marked as units are. You are told when no unit is free to take an order.
- **The ground meets a building in a clean line.** The edge was jagged.
- **Trees and stones stand along the slope** they are on.
- **Shut doors look shut from far away.** They were black holes.
- **The mission's music plays from the start,** under the briefing.
- **Credits** opens from the main menu.

There are also many smaller corrections to lights, effects, weapons, panels and briefings.

## What you can play

This is an early version. The first two campaigns, *Tara. The Home Base* (the training) and *Tricky Tellus*, are playable. Everything else is still in testing: it starts, but you may not be able to win it. Nobody has yet played the last six missions, from *Interception* on, from start to end; our automatic tests win them, but we do not know how hard they are.

**[All the keys are here.](https://github.com/dragonee/openparkan/blob/main/CONTROLS.md)** It starts in a window the first time: Alt+Enter makes it fullscreen, and openparkan remembers that.

## What is missing

- **A saved game is for the version that saved it.** A later openparkan may not load it, and none loads the original game's. The training campaign has no saves, as in the original game. The missions you have won are remembered.
- **There is no multiplayer.**
- **Some things are still a little different from the original,** in how they look and in how the enemy behaves. If something looks wrong to you, tell us.
- **Only the English Steam version of the game has been tested.** The GOG version has not been tried.

## If you cannot win a mission

A mission opens when you win the one before it. You can open all of them. Close openparkan, run this once, and open it again:

- **Windows:** press Win+R, type `cmd` and press Enter. Paste this line and press Enter:
  ```bat
  md "%APPDATA%\openparkan\MISSIONS" 2>nul & (echo.& echo [COMMON]& echo ALL_AVAILABLE=1)>>"%APPDATA%\openparkan\MISSIONS\dispatcher.ini"
  ```
- **macOS:** open *Terminal*, paste this line and press Enter:
  ```sh
  d="$HOME/Library/Application Support/openparkan/MISSIONS"; mkdir -p "$d" && printf '\n[COMMON]\nALL_AVAILABLE=1\n' >> "$d/dispatcher.ini"
  ```
- **Linux:** the same, in a terminal:
  ```sh
  d="${XDG_DATA_HOME:-$HOME/.local/share}/openparkan/MISSIONS"; mkdir -p "$d" && printf '\n[COMMON]\nALL_AVAILABLE=1\n' >> "$d/dispatcher.ini"
  ```

To have them open one by one again, open `dispatcher.ini` there and delete the two lines, `[COMMON]` and `ALL_AVAILABLE=1`. The missions you have won stay won.

## Your own files

Your settings, the missions you have won, your warbot designs and the log `openparkan.log` are in a folder of your own. openparkan writes nothing into the game's folder.

| | |
|---|---|
| **Windows** | `%APPDATA%\openparkan` — paste it into the address bar of File Explorer |
| **macOS** | `~/Library/Application Support/openparkan` — in Finder, *Go → Go to Folder…* |
| **Linux** | `~/.local/share/openparkan` |

## Something went wrong?

[Tell us about it here](https://github.com/dragonee/openparkan/issues/new/choose), with the file `openparkan.log`. You need a GitHub account, which is free. Please do not send any of the game's own files.
