# The RsLi archives and the game's font

Of the 118 archives the game ships, 116 are in the [NRes](../01-nres.md) format. Two are not:
`gamefont.rlb` and `sprites.lib`. They are in another, **RsLi**, whose list of contents is
encrypted. They hold pictures for the cockpit and the menus, and a font, all made for a way of
drawing that is no longer in the game.

The fonts you do see on the screen are the same kind of file, kept in other archives. This page
explains them too.

The proof behind this page is in [evidence.md](evidence.md), under the same headings, with every
layout in full. [references.toml](references.toml) lists the places in the game's code, and
[history.md](history.md) has the questions that were closed and the readings that turned out wrong.

## What is in the two archives

| archive | file | what it is |
|---|---|---|
| `sprites.lib` | `COCKPIT.TEX` | the radar's screen and the aiming mark |
| | `INTERF1.TEX` to `INTERF8.TEX` | the interface; the first has window frames, buttons, the cursor arrow, and the check and cross icons |
| | `LOGO.TEX` | the logo |
| | `SPRITES.TEX`, `SELECTS.TEX` | other pictures for the interface |
| | `GEIZER1.TEX` to `GEIZER6.TEX`, `2GEIZER1.TEX` to `2GEIZER6.TEX` | two animations of a geyser, six pictures each |
| `gamefont.rlb` | `ARIALTEX.TFT` | a font |
| | `PAL.PAL` | the palette that font takes its colours from |

Once unpacked, the pictures are ordinary [textures](../02-texm.md), from 64 × 64 to 256 × 256.
openparkan's tools open both archives:

```
uv run openparkan ls sprites.lib                               # what is inside
uv run openparkan textures sprites.lib --out /tmp/ui --alpha   # the pictures, as PNG files
uv run openparkan font --out font.png                          # the letters of gamefont.rlb
```

**The game never opens either archive.** Neither name occurs in any file of the install, while the
name of every other archive does. The two belong to a software renderer, one that draws with the
processor alone. The shipped game has had that part taken out: its functions are still there, but
empty.

The palette shows it best. After its 256 colours comes a table of 256 × 256 entries, which says
what colour two others make when they are mixed. That is how a renderer with only 256 colours
blends one into another. Nothing uses it now.

## How an archive is put together

1. **A header** of 32 bytes: the letters `NL`, a version, the number of files, the sum of their
   unpacked sizes, and a key.
2. **A list of contents**, 32 bytes for each file: its name, how it is packed, where it starts, and
   its size packed and unpacked.
3. **The files**, packed.

**Only the list is encrypted**, and the key to it is in the header. Every byte is combined with one
from a stream of bytes that the key sets off. The rule is a few lines long and is in the
[evidence](evidence.md#the-entry-table-is-encrypted).

The stream runs on from one entry to the next. So the list has to be decrypted from its
beginning, and a rule that is nearly right gives nothing readable at all. Without the list there is
no telling where a file begins, which is why these archives look like noise in a hex editor.

The format's name, the layout of an entry and the ways of packing were first described by the
[fparkan](https://fparkan.popov.link/reference/rsli/) project. The rule for the key was read from
the game.

## How the members are packed

The format allows for seven ways to store a file. The two archives use two of them.

- **All the pictures use Deflate**, as a raw stream.
- **The font and its palette use LZSS.** It goes through the file keeping the last 4,096 bytes it
  wrote, and replaces a run it has seen before by the place and the length of the earlier one.

Three things about this LZSS are easy to get wrong:

- the place is a position in the store of 4,096 bytes, not a distance back from where you are;
- the store starts out full of spaces;
- writing starts at position 4,078 of it, not at 0.

**With any of these wrong, a file still unpacks correctly for its first few kilobytes.** Its size
comes out right as well, because the output is cut to the size in the list. So look at the picture
before you trust the result.

`INTERF8.TEX` is one byte shorter than the list says. Its data ends before that byte, so nothing is
missing.

## The game's fonts

Eleven fonts ship, all in the same format:

| archive | fonts | used for |
|---|---|---|
| `ui/font.lib` | a game font `gf_`, a tool font `tf_` and a menu font `mf_`, each for 640 × 480, 800 × 600 and 1024 × 768 | everything on the screen: the cockpit and the menus |
| `sys.lib` | `ARIALTEX.TFT` | the bright green debug text |
| `gamefont.rlb` | `ARIALTEX.TFT`, a different one | nothing |

`ui/menu_resources.cfg` says which font is used at which screen size. It also names a fourth, a help
font, that does not exist.

A font file has three parts:

- **four measures**: the height of a letter, the height of a row as a share of the picture, the space
  after each letter, and the width of a cell for text where every letter is equally wide;
- **256 records**, one for each possible character: where its letter is in the picture, and how
  wide it is;
- **one picture** with all the letters, in rows with nothing between them.

The game font's letters are 7, 9 and 11 pixels high at the three screen sizes. The menu font's are 12
at the smallest and 19 at the largest.

## How a line of text is drawn

**One pixel of the picture is one pixel on the screen.** Text is not stretched: each screen size has
fonts of its own.

**After each letter the pen moves by the letter's width and one more.** A letter's cell is just as
wide, so letters neither overlap nor leave a gap that the picture does not have.

**The colour of the text multiplies the colours of the picture.** In most of the fonts a letter has a
white body and a dark grey shadow. The body takes the colour asked for, and the shadow comes out as
the same colour at a quarter of its strength. The tool fonts have no shadow, and nor does the font of
`gamefont.rlb`.

**The edges are hard.** A pixel is either drawn or left out. There is no smoothing and nothing is
half see-through.

A letter can also change colour from top to bottom. The game does that in one place that has been
found, the rows of the [warbot designer](../37-designer/).

## Which character draws which glyph

A **glyph** is the picture of one character. A font's glyphs are numbered from 0 to 255.

**The number of the character is the number of the glyph.** The game takes each byte of a text and
draws the record with that number. It does not turn a character that the font lacks into a question
mark. Such a character draws nothing, and leaves a space about half as wide as the line is high.

**The fonts are Russian.** The interface's nine have the whole Cyrillic alphabet, in the places
that Windows gives it (code page 1251). All the English release's text files are plain English
letters, so almost none of it is ever seen.

One Cyrillic letter is. The name *Àskold* in the game's texts begins with the code of the Russian
**А**, left behind by the translation. The interface's fonts have an А there, and in a recording it
looks like any other A.

The other two fonts keep Cyrillic in the places that DOS gave it (code page 866). The game has a
table that converts one to the other. It turns the table off for every font of the interface.

## Where the words stand

**The font does not decide how far apart lines are.** The game draws one line at a time, and each
part of the interface adds something of its own to the height of the font:

| from one line to the next | where |
|---|---|
| the height + 1 | the briefing's subtitles, the list of what a research leads to, the hint in the warbot designer, the debug console, the parts of a wrapped line on the help screen |
| the height + 2 | the message box, the lines about a unit, the factory's panel, the panel at a mission's end, the designer's box about a part |
| the height, or 1.5 times it | the help screen, from one entry to the next |
| 1.5 times the height | one list in the menu font |
| a fixed 20 and 19 | the objectives, and the wingman panel |

A letter's cell is the height + 1, so the first group stands with no gap.

**In a row, words are centred by the font's height.** The interface is laid out for a screen of
640 × 480 and scaled up. Most of its pieces are 19 units high, and in those the words stand 6 units
down at every screen size.

**Across, words are centred in three ways**, which differ in how they round a half: some
pieces round it to the nearest even number, some drop it, and others round the place as a whole.
The words end up a unit apart at most. openparkan does in each place what the game does there.

## What isn't known

- What draws text with letters of equal width, or centres each in a cell. The game can do both, but
  who asks for it has not been looked up.
- Where the old renderer drew each of the pictures in `sprites.lib`. That part of the game is gone.
- What four of the bytes in each entry of an archive's list are for. The game skips them.
