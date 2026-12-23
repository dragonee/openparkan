<!-- A paragraph is one line here: the releases page keeps every line break. -->
openparkan plays **Parkan: Iron Strategy** from your own copy of the game. It has none of the game in it: you need the game too, which [Steam](https://store.steampowered.com/app/953820) and [GOG](https://www.gog.com/game/parkan_iron_strategy) sell.

| | |
|---|---|
| **Windows** 10 or later | `openparkan-…-windows-x86_64.zip` — unpack it and open `openparkan.exe`. If Windows says it protected your PC: *More info*, *Run anyway*. |
| **macOS** 11 or later | `openparkan-…-macos.zip` — unpack it and open `openparkan`. The first time macOS refuses: go to *System Settings → Privacy & Security* and press *Open Anyway*. |
| **Linux** x86-64, Ubuntu 22.04 or as new | `openparkan-…-linux-x86_64.AppImage` — allow it to run (*Properties → Permissions*, or `chmod +x`) and open it. |

**Where the game is.** openparkan looks in Steam's and GOG's folders. If it does not find the game it asks for its folder — the one with `iron_3d.exe` in it — and remembers it.

On a Mac or Linux, where the stores do not install it as it is for Windows: copy the folder over from a Windows computer, or in Steam on Linux turn on Proton for the game and install it.

## What is new since alpha.1

**Your saved games from alpha.1 do not load in this version.** The missions you have won, your settings, your keys and your warbot designs are kept.

- **Robots cast shadows.**
- **In the two single missions** the enemies now build towers and gather to defend their base.
- **A game saved while you are in a warbot** loads with you in it.
- **Light and effects are closer to the original:** the glow of an explosion on the ground, the flash of a shield that is hit, reflections in the water, the sky, and the light inside buildings. Parts shot off a robot fly away from the hit and fall to the ground.
- **Warbots find their way better** around buildings, through doors and onto docks, and the animals walk and fly more as they do in the original.
- **The practice targets in the first mission** stand on the ground. They hung in the air or were sunk into it.
- **You hear your hero breathe** on foot, quietly, as in the original. It is not a fault.

There are also many smaller corrections to weapons, menus and panels.

## What you can play

This is an early version. The first two campaigns, *Tara. The Home Base* (the training) and *Tricky Tellus*, are playable. Everything else is still in testing: it starts, but you may not be able to win it.

**[All the keys are here.](https://github.com/dragonee/openparkan/blob/main/CONTROLS.md)** It starts in a window the first time: Alt+Enter makes it fullscreen, and openparkan remembers that.

## What is missing

- **A saved game is for the version that saved it.** A later openparkan may not load it, and none loads the original game's. The training campaign has no saves, as in the original game. The missions you have won are remembered.
- **There is no multiplayer.**
- **Some things do not look as they do in the original:** the light and the colour of some buildings, plants, birds and lava, and the jagged edge of the ground around buildings.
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
