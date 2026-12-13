# The keys

What every key does, unless you have [changed it](#your-own-keys), here or in the game itself: keys
changed there are kept. Keys go by their place and are named as a US keyboard has them, so on
another layout `Z` is the key left of `X`, and `~` the one above Tab. *Keypad* is the block of
digits at the right of a full keyboard.

On a Mac the F keys are the brightness, the volume and so on until you hold Fn, so for F12 press
Fn and F12. *System Settings › Keyboard* can turn that round. Page Up and Page Down are Fn with the
arrows up and down.

## The window

| What it does | Key |
|---|---|
| Fullscreen, or a window again | `Alt+Enter`; on Windows and Linux also `F11`, on a Mac also `Ctrl+Cmd+F` |
| Let the mouse go to use another window, on a Mac | `Cmd`; a click takes it back |

In a window the mission takes the mouse once you click in it, and in fullscreen at once. While
another window has the keyboard the mission waits for you.

## On foot and in a warbot

Moving the mouse turns you, or the turret of the warbot you are in, and tilts your sight.

| What it does | Key |
|---|---|
| Walk or drive forward | `W` or `Up` |
| Walk or drive back | `S` or `Down` |
| Sidestep left | `A` or `Left` |
| Sidestep right | `D` or `Right` |
| Walk straight on by yourself, and stop | `Q`; a sidestep or a step back stops you too |
| Faster, and keep that speed | `Keypad +` or `=`, held |
| Slower, and then backwards | `Keypad -` or `-`, held |
| Full speed ahead | `Keypad *` or `Backspace` |
| Stop | `Keypad /` or `/` |
| Look around with the mouse while held | `Left Shift`; your guns stay where they aim |
| Zoom in and out | `Z` |
| See yourself from outside; again for the next place | `C`; the fifth press is back inside |

### Weapons and systems

| What it does | Key |
|---|---|
| Fire the weapons that are on | `Left mouse button` |
| Weapon 1 to 8, on or off | `1` `2` `3` `4` `5` `6` `7` `8` |
| Every weapon on | `0` |
| Repair system, on or off | `G` |
| Camouflage, on or off | `H` |
| Infrared, on or off | `N` |

### Targets and wingmen

| What it does | Key |
|---|---|
| Target what you are looking at | `Right mouse button` |
| Target the next unit on the radar | `Tab` |
| Target the next or nearest enemy | `E` |
| Target the next or nearest friend | `T` |
| Take a neutral warbot, or get into one of yours | `Enter`, with it as your target and within 20 m |
| Give your wingmen an order | `~` for all of them, then `1` to `9` for the order; with Shift held you pick them by number first, then `~` again |

A building is taken by standing on its control pod.

## Only in a warbot

| What it does | Key |
|---|---|
| Climb | `R` or `Page Up`, in one that flies |
| Sink | `F` or `Page Down`, in one that flies |
| Turret lock, on or off | `Keypad 5` or `X`; locked, the hull turns after the turret |
| Turn the hull left, the turret lock off | `,` |
| Turn the hull right, the turret lock off | `.` |
| Who drives | `Y`: you; the warbot, while you aim and fire; the warbot alone |
| Open the command view, in a command centre | `Enter` |
| Get out | `Esc` |

## Command view

A bunker's pod opens it, and Enter in a command centre. Moving the mouse to an edge of the screen
turns the camera.

| What it does | Key |
|---|---|
| Select a unit or a building; send the selected ones | Left click, in the world or on the map |
| Select every unit in a box | Left button held and dragged |
| Undo: the building you are placing, the order, the selection, the page | Right click |
| Camera forward | `Up` |
| Camera back | `Down` |
| Camera left | `Left` |
| Camera right | `Right` |
| Camera up | `Page Up` |
| Camera down | `Page Down` |
| Zoom in and out | `Z` |
| Turn the building you are placing left | `,` |
| Turn the building you are placing right | `.` |
| The page of warbots | `Alt+W` |
| The page of transports | `Alt+C` |
| The page of builders | `Alt+B` |
| The research centre's page | `Alt+R` |
| The factory's page | `Alt+P` |
| Close the map, then the page, then leave | `Esc` |

## Screens

These work everywhere in a mission.

| What it does | Key |
|---|---|
| Help: the mission, the keys and every message so far | `F1`; the game waits meanwhile |
| Mission objectives | `F12` |
| Satellite map | `M` |
| The map less see-through | `]` |
| The map more see-through | `[` |
| Hide the message at the top, or show it again | `F2` |
| Game menu | `F3`, and on foot `Esc` |
| Quick save | `F7` or `K`, for keep; not in the training campaign |
| Quick load | `F8` or `O`, for open; not in the training campaign |
| Skip the briefing | `Esc` |
| Close whatever is open, then the view you are in | `Esc` |
| Leave a mission that is won or lost | `Esc` |
| Start a lost mission again | `R` |
| Go to your saved games from a lost mission | `L` |

In the help screen Tab and the left and right arrows turn the pages, and the up and down arrows and
the wheel scroll. Its second page has every key as you have it.

A factory's, a research centre's and the warbot designer's screens are used with the mouse, and Esc
closes them. While you type a design's name or a saved game's, Backspace deletes and Enter saves.
The game menu's *Save game* has six places: click one, click it again to name it, and press Enter.
*Cancel* goes back; Esc does nothing there.

## Your own keys

In the main menu, *Options* and then *Customize controls*. The four icons at the top are for being
on foot, in a warbot, in a command view, and for the rest; the left and right arrows turn them too.
Pick a command, with a click or with Enter, and press the key you want for it, or a mouse button.
Esc leaves it as it was.

- **A key does one thing.** If something else had the key, the line at the bottom says what, and
  that is red if it has no key left. Give it another.
- **The tick keeps your keys**, the cross drops what you changed, and the arrow beside them gives
  back every key as it was.

They hold from the next mission you start.

### The file

openparkan keeps the keys you have changed in `keys.man`, in its own folder: `openparkan` in
`~/Library/Application Support` on a Mac, in `%APPDATA%` on Windows, and in `~/.local/share` on
Linux. The game's own files are never changed. **Delete `keys.man` to have every key as it was.**
With it a command can have two keys, or none, which the menu cannot give it.

It is a text file. A line is a command, a key to hold with it or `SCAN_NULL`, and the key:

```
CMD_OBJ_MOVE_FORWARD    SCAN_NULL SCAN_I        // I walks, and W and the arrow no longer do
CMD_JAMES_SATELLITE_MAP SCAN_NULL SCAN_J
CMD_JAMES_SATELLITE_MAP SCAN_ALT  SCAN_M        // two lines for two keys
CMD_PAGER               SCAN_NULL SCAN_NULL     // no key
```

- `Command.dsc` in the game's folder has the names of the commands, and `ScanCode.dsc` those of the
  keys. openparkan has more: `SCAN_ALT`, to hold; and the commands `OWN_WALK_STRAIGHT`,
  `OWN_LOOK_AROUND`, `OWN_PAGE_UNITS`, `OWN_PAGE_TRANSPORTS`, `OWN_PAGE_BUILDERS`,
  `OWN_PAGE_RESEARCH` and `OWN_PAGE_FACTORY`.
- A command in the file has the keys it has there, and no other. One that is not keeps its own,
  but for a key that the file gives to something else.
- The same key can do one thing in a warbot and another in a command view, as `,` does. Otherwise
  it does one thing: of two lines with the same key the first holds.
- A line openparkan cannot use is passed over, and `openparkan.log`, beside the file, says why. The
  others hold.
- `Esc` and `F11` stay as they are, and so do the mouse's movement, the keys of the menus and those
  of a mission that is over. What a unit does while you hold a key, such as walking, takes no
  second key to hold with it.

`openparkan --game-keys` plays with the game's own keys alone, whatever is in the file.

## Menus

| What it does | Key |
|---|---|
| Move | `Up`, `Down` |
| Change a setting | `Left`, `Right` |
| Choose | `Enter`, `Space` or a click |
| Back | `Esc` |
