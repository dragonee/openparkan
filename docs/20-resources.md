# The resource descriptor — how a name finds its bytes

When a mission plays a line of speech or shows a message, its files do not say where
the sound or the words are kept. They give a name, such as `T01_T01`, and a short list
elsewhere says which file in which archive that name stands for, or which line of the
game's text. The list is called a **descriptor**. The game's sounds, its music, its
interface pictures, its fonts and its lines of dialogue are all found through them.

For anyone who wants to change the game's speech or its words, this is the table to
follow. A line of dialogue is two steps from the file that asks for it:

```
briefing.cfg   TextResID = "T01_T01"
TextRes.cfg    T01_T01   = 8
TextRes.dll    string 8  = 'Tara, The Home Base. Mission 1: "Line of fire".'
```

Its voice is found the same way, through the mission's own `mission.cfg`, which leads
to `t01_t01.wav` in `voices.lib`. See [21-briefing](21-briefing/).

```
$ uv run openparkan resources --text ISFINAL
# 3 of 173 names match 'ISFINAL'
  ISFINAL_01      156  Captain, the portals have opened! The rebels are crushed…
  ISFINAL_02      157  Our forces have landed on Laks. The ruins of the Black Tower…
  ISFINAL_03      158  If you hear us, respond...
```

## What a descriptor looks like

The same six-line shape turns up in `mission.cfg`, in `ui/*.cfg` and in
`DATA/TextRes.cfg`:

```
object  briefing_sounds
 desc       = "resource"
 library    = "voices.lib"
 libtype    = "multi"
 type       = 4
 T01_T01    = t01_t01.wav
 T01_T02    = t01_t02.wav
end

object text_resources
 desc       = "resource"
 library    = "data\TextRes.dll"
 libtype    = "multi"
 type       = 6
 T01_T01    = 8
 T01_T02    = 9
end
```

`desc = "resource"` marks the object, the keys after it describe the
library, and **every other key is a binding**: a name the rest of the game
quotes, against either a member of that library or an index into it. It is the
`object … end` syntax `mission.cfg` uses for everything
([04-missions.md](04-missions.md)).

**132 descriptor objects across 32 files bind 751 names, and all 751
resolve** — 507 by member name, 244 by index. Read by
`openparkan.resources`, listed by `uv run openparkan resources`.

## The seven libraries

| library | members | bound by |
|---|---:|---:|
| `voices.lib` | 234 | 37 descriptors |
| `sounds.lib` | 167 | 60 |
| `ui/minimap.lib` | 53 | 29 |
| `ui/ui_back.lib` | 32 | 1 |
| `ui/ui.lib` | 15 | 2 |
| `ui/font.lib` | 9 | 2 |
| `DATA/TextRes.dll` | 173 strings | 1 |

Six are [NRes](01-nres.md) archives. The seventh is not an archive at all: it is a
Windows DLL that holds nothing but [text](#textresdll--the-games-script-is-a-string-table).

## `type` — five values, one of them borrowed

`libtype` is `multi` on all 132. `type` sorts them by what the library holds —
*measured*:

| type | | descriptors | libraries |
|---:|---|---:|---|
| 1 | textures | 32 | `minimap.lib`, `ui.lib`, `ui_back.lib` |
| 2 | fonts | 2 | `font.lib` |
| 4 | sounds, played once | 68 | `sounds.lib`, `voices.lib` |
| 5 | music, played over and over | 29 | `sounds.lib` |
| 6 | text | 1 | `TextRes.dll` |

Nothing uses 3.

The borrowed one is 6. **6 is Win32 `RT_STRING`**, so a descriptor over a PE states the
Win32 resource type directly.

### What 4 and 5 decide is the loop

Status: *read*, and *measured*.

**Type 5 means looping and type 4 means once.** Both name `sounds.lib`, and the
**role** separates them: all 29 type-5 descriptors are `ambient_music_loop`, the
mission's theme, and type 4 is every one-shot beside it — including all 29
`ambient_music_variation` descriptors, so the theme's own variations are type 4
(*measured*).

`services.dll`'s loader switches on the `type` twice.

1. The **object** comes from the table at `0x1000a17c` (`0x100096e1`), where types 4,
   5 and 7 share one case (`0x100097ff`, a 0x20-byte resource of kind 3, vtable
   `0x1003a498`), so to this point the three are alike.
2. Each **binding** then goes through a second table, `0x1000a198` (`0x10009909`),
   whose cases differ by one immediate: the flags the sound is built with are **0**
   for type 4, **2** for type 5 and `0x200` for type 7 (`0x10009ab2`, `0x10009ae3`,
   `0x10009b14`).

`Ngi32.dll` keeps that word at the sound's `+0xc` (`0x1000e980`, masked by `0x702`)
and its play shifts bit 1 out as `IDirectSoundBuffer::Play`'s looping flag
(`0x1000eb15`–`0x1000eb1c`). See
[34-progression](34-progression/evidence/sound.md#ambient-sound).

## Which binding answers a name

None of the three rules here makes a difference in the shipped files beyond one sound
of `Single.02`. They matter to anyone who writes files of their own.

### A repeated key keeps the later line

Status: *read*, and *measured*.

Each binding is stored with `map[name] = sound` (`0x10009b32` into the `operator[]` at
`0x1000b6b0`, the result written at `0x10009b37`), so a name written twice ends as its
second value.

One shipped descriptor does it: `MISSIONS/Single.02`'s `ambient_music_variation`
writes `DAY_VARIATION1` twice, so its 8 lines bind 7 names and `atm_bees.wav` never
plays there. Across the 29 missions, 171 variation lines bind 170 names, and this is
the only repeat.

### Two descriptors that bind one name: the first read answers

Status: *read*, and *measured*.

The loader files each descriptor on one of four lists by `type` (its third switch,
`services.dll:0x1000a1b4`): 1 at the manager's `+4`, 2 at `+0x10`, 3 at `+0x28`, and 4,
5 and 7 together at `+0x1c`, appended as they are read (`0x10009c1a`); 6 goes on none.
A sound's name is looked up on the `+0x1c` list from its head (slot 6, `0x1000a520`),
and the first descriptor that binds it answers.

The game reads `ui/game_resources.cfg` before a mission's `mission.cfg`
(`iron3d.dll:0x1005c887`, `0x1005f7fd`), so the game's own names are asked first.

*Measured*: it decides nothing in the install. The 29 missions' sound descriptors bind
415 names and none is bound by `ui/game_resources.cfg` or twice in its own file; the
two `ui/` files bind three names both, alike
([34-progression](34-progression/evidence/objectives.md#messages)).

### A name matches byte for byte

Status: *read*, and *measured*.

**`t01_t01` is not `T01_T01`. The descriptor's own words ignore case.**

**The names.** Every map the manager keeps compares two names with a `repe cmpsb` over
the shorter and then their lengths: `0x1000ec70`, the maps' less-than, which all 106 of
its callers use, and `0x1000ed20`, the three-way compare a descriptor's find confirms
with.

- The sound walk asks each descriptor on the `+0x1c` list whether it binds the name
  (`0x1000a541`, its slot 1, `services.dll:0x10008d70`) and then finds it in that
  descriptor's map (`0x1000a577`).
- The text a type-6 descriptor binds goes into a map of the manager's own at `+0x34`
  (`0x10009da0`–`0x10009dba`), which slot 7 reads (`0x1000a730`).
- Nothing between the file and a map changes a name's case. A binding goes in under the
  parsed line's own string (`0x10009b2a` → `0x1000b6b0`, the same compare inline), and
  of the routines the loader's parse reaches by direct calls the only one that changes
  a character's case is the CRT's `tolower`, which it reaches through `_stricmp`
  (`0x1002ff70`) alone.

**What the loader does match ignoring case is its own vocabulary**, all through
`_stricmp`: the block's property lookup it reads `desc`, `type`, `library` and
`libtype` with takes the first line whose key matches (`0x1001a800`); a line whose key
is one of the four binds nothing (`0x10009894`–`0x100098e8`); and `desc`'s value is
compared with `resource` (`0x10009419`).

*Measured*, it decides nothing in the install. The 751 bindings bind 315 names, no two
a case apart, and every name the install asks a descriptor for is written as it is
bound:

- 916 values in the `.cfg` files (`TextResID` 277, `texture` 256, `SoundResID` 165,
  `text_resource` and `voice_resource` 99 each, the three fonts' 18 and
  `sound_resource` 2);
- 66 strings in `iron3d.dll`.

The one string of any binary that names a binding only ignoring case, `iron3d.dll`'s
`splash`, is a key of `ui/shell_ctrls.cfg`'s `backgrounds` object, the splash screen's
background, not a name asked; the same file asks for the splash's sound as `SPLASH`.
All 132 descriptors write the four keys and `resource` in lower case.

The toolkit and the engine match as the manager does (`openparkan.resources`,
`parkan_formats::resources`).

## `TextRes.dll` — the game's script is a string table

`DATA/TextRes.dll` is a resource-only PE. Its string table holds **173
strings** in 13 blocks, ids 8 to 193, all under language 1033 (US English).

`TextRes.cfg` names **173**, and the two sets are equal: every name has a
string and every string has a name. Nothing is orphaned in either direction.

Reading it needs the PE's own directories rather than an NRes table, which is
about fifty lines of structure and no dependency. A block always writes sixteen
lengths and the unused ones are zero, which is the file saying *this id is not in use*
rather than *this string is empty*; the reader drops those.

The strings are UTF-16 and read as English throughout. One artefact survives
the translation: **three of the 173 carry a character above U+007F**. One is
the name *Аskold*, which kept its Russian А both times it appears; the other
two are a curly apostrophe and an ellipsis.

## Verified by

Everything above is re-derived by `uv run openparkan verify`.

## What isn't known

- **Which library a type *must* have.** The five values are read off 132
  shipped descriptors; the engine may accept more.
- **What type 7 is for.** The loader takes it as a kind of sound, built with the flag
  `0x200`, and no shipped file uses it.
- **Whether an index-bound name could also be name-bound.** Both forms appear,
  and no library carries both, so nothing here says the engine prefers one.
- **The other Win32 resource types.** `TextRes.dll` carries only
  `RT_STRING`; no other DLL in the installation was searched for resources.
