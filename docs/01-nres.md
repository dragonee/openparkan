# NRes — the container format

Parkan: Iron Strategy keeps its textures, sounds, models and maps in archives:
single files that hold many smaller ones. NRes is the kind it uses for almost all
of them, so this is the first page to read for anyone who wants to look inside
the game's data.

An NRes file is a short header, then the files it holds, called its *members*,
one after another, and at the very end a directory. The directory says of each
member what it is called, what type it is, how long it is and where it starts.

A Steam install has 116 of them, with 6697 members in total: `*.rlb`, `*.lib`,
`*.dlb`, `*.res`, the research trees `*.trf`, and each map's `Land.msh` and
`Land.map`. Two files with the same endings are of another kind, `gamefont.rlb`
and `sprites.lib`: they are [RsLi](12-rsli/).

To look inside one:

```
uv run openparkan ls Textures.lib --type Texm
uv run openparkan extract sounds.lib --out /tmp/sounds
```

## Layout

```
offset  size  field
0x00       4  magic, always the ASCII bytes 'NRes'
0x04       4  uint32 version, always 0x00000100
0x08       4  uint32 member count
0x0C       4  uint32 total file size (matches the file exactly, always)
0x10     ...  member payloads, each padded to an 8-byte boundary
   (end)      directory: member count x 64-byte records
```

The directory sits at the very end, so it is found at
`filesize - count * 64`. Member payloads occupy everything between the header
and the directory.

## Directory record (64 bytes)

```
offset  size  field
0x00       4  type. Either a FourCC tag ('Texm', 'SWAV', 'MESH', 'CTLD', ...)
              or, in per-map files, a small little-endian integer used as a
              stream selector
0x04       4  uint32 element count -- the number of records in the payload,
              where the payload is an array; zero otherwise.  In
              `Material.lib` it is a flags byte instead (see below)
0x08       4  zero in every shipped file except `Material.lib`, where it is
              the record's format version
0x0C       4  uint32 payload size in bytes
0x10       4  uint32, always 1
0x14      32  name, NUL-padded ASCII
0x34       4  zero in every shipped file
0x38       4  uint32 payload offset from the start of the file
0x3C       4  uint32 index — a member ordinal that is *not* the directory
              position and *not* the file order
```

## Things worth knowing

**Alignment.** Every member offset in all 116 archives is a multiple of 8, and
the 1–7 byte gaps between members are zero-filled. Any writer has to reproduce
this padding to round-trip a file.

**The `index` field is not the directory position.** In `system.rlb` the
directory order is `0, 5, 6, 7, 8, 9, 10, 11, 12, 16, 1, 4, 15, 13, 14, 2, 3`.
Treat it as an opaque id the engine uses to cross-reference members; do not
assume it matches iteration order.

**The element count at +4 is sometimes essential.** It is zero on most members
and non-zero on 2119 of 5928 across the install. `ArealMap.dll` reads its areal
count from this field and nowhere else, so [`Land.map`](08-arealmap.md) cannot
be parsed without it. For terrain streams it equals `size / stride` exactly —
231 of 231 streams across all 33 maps — which independently confirms the vertex
and face counts derived from the stream data itself.

**`Material.lib` uses the words at +4 and +8 for something else.**
- **+8 is the record's format version**, 6 on all 905. `World3D.dll`'s parser
  gates the header's last four fields on it, so a member of this archive cannot
  be parsed without reading its directory entry first.
- **+4 is a flags byte.** Bit 1 and bits 2–5 each go into a field of the loaded
  material, and the byte separates the library by transparency: not one of the
  54 materials whose byte is 0 names a texture that carries alpha, and 416 of
  the 417 whose byte is 2 name an `ARGB8888`.

See [07-objects](07-objects/evidence/materials.md#the-material-chain).

**Names are not unique.** In `Land.msh` every member is called `Land` and only
the numeric type distinguishes them. Look members up by type there, by name
elsewhere. `NResArchive` offers both (`find`, `one_of_type`).

**Case is inconsistent.** `Mistips.mis` and `mistips.mis` both occur across
mission directories, as do mixed-case member names. Look up case-insensitively.

## Type tags seen in the shipped data

| Tag | Where | Contents |
|---|---|---|
| `Texm` | `Textures.lib`, `ui/*.lib` | textures ([02-texm.md](02-texm.md)) |
| `SWAV` | `sounds.lib`, `voices.lib` | RIFF/WAVE, uncompressed |
| `MESH` | `static.rlb`, `system.rlb` | object geometry |
| `CTLD` | `static.rlb`, `system.rlb` | `.ctl` controller data |
| `EXPL` | `system.rlb` | explosion definitions |
| `WEAR`, `NDPR`, `CTPT` | `static.rlb` | per-object tables |
| `BULL`, `WPNS` | `objects.rlb` | projectile and weapon records |
| `INTO`, `EXTO`, `STAT`, `FORT`, `BTLU` | `objects.rlb` | object class records |
| `SUND`, `SUNO` | `system.rlb`, `objects.rlb` | sun / lighting |
| `TRF0`–`TRFB` | `MISSIONS/SCRIPTS/*.trf` | the [research tree](16-research/) |

## Verified by

`uv run openparkan verify`: header size agreement, 8-byte alignment,
non-overlapping ranges and zero-filled padding over all 116 archives, plus the
element-count field against `size / stride` for every terrain stream.

## What isn't known

- **What the `index` field counts.** It follows neither the directory's order nor
  the order of the members in the file.
