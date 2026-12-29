# How these pages are written

Two kinds of reader come here. One wants to know how the game works. The other,
a person or an agent, is checking a claim or looking for the place in the code
it came from. They get separate files.

## The files

A small subject is one page, `NN-name.md`. A large one is a folder:

| file | holds | written for |
|---|---|---|
| `README.md` | what the thing is and how it works; what isn't known | someone reading |
| `ground.md`, … | more of the same, where one page would be too long | someone reading |
| `evidence.md`, or `evidence/ground.md`, … | how we know: offsets, addresses, counts, controls | someone checking |
| `references.toml` | each address cited: its module, what is there, the page that cites it | searching |
| `history.md` | questions closed, and readings that turned out wrong | someone asking *when did we learn that* |

The number never changes. Code comments cite `docs/24`, and there are thousands
of them.

## A page for people

- **Start with what it is and what a player sees.** Two to four sentences, before
  any mechanism.
- **Say what the game does.** How we know belongs in the evidence. No addresses,
  field offsets, class or slot names, research dates, or *read* and *measured*
  tags.
- **Say plainly what is uncertain**: "inferred", "not seen in a recording", "not
  known".
- **Tell things in the order they happen**, or from the general to the special.
- **One idea to a paragraph.** Use a list for things of a kind and a table for
  figures, with their units.
- **Keep a figure if a reader could use it**: a speed, a range, a time. Leave out
  the counts that only prove something.
- **Use the names the game shows** — *Large Factory*, not `fr_b_plant` — and give
  the file name only where the reader would go and open it.
- **Explain a term the first time**, or link it to the [glossary](glossary.md).
- **3,000 words at most.** When a page outgrows that, split it by subject.

Everything on the page must stand in its evidence, under the same `##` heading.

## Evidence

- **It says what is true now.** When a reading is overturned, change the text and
  put the old reading in `history.md`. Never strike a line through and add the
  answer after it.
- **Each claim keeps its tag**: *measured* is counted over the shipped files, and
  most are re-derived by `openparkan verify`; *read* comes from the disassembly
  at the address given; *seen* is in a recording; *derived* follows from those;
  *guess* fits and is not established.
- **A negative carries its control**: the same search, asked where the thing is
  known to be, finding it.
- **An address needs a module.** Every module is loaded at the same base, so an
  address alone could be in any of them. File each one in `references.toml`.

## History

One entry to a question, under the date it closed: what was asked, what the
answer was, and what earlier reading it overturned. Nothing else in the docs
should tell the story of how something was found.

## Checking

`uv run pytest -q tests/test_docs.py` takes under a second and needs no game. It
checks that links resolve, that a page and its evidence have the same sections,
that pages for people are short and free of addresses, that nothing is struck
through, and that no address is filed twice. `analysis/coverage.py --check` then
holds the references to the binaries.
