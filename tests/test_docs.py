"""The documentation holds together: links resolve, a page and its evidence match, and no
address is filed twice.  Needs no game.  The layout is described in docs/README.md."""

import os
import re
from collections import Counter
from functools import cache
from pathlib import Path

import pytest
import tomllib

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"
SKIP = {".venv", ".cache", ".git", ".claude", ".playthrough", ".codegraph", "target",
        "node_modules"}
FOLDERS = sorted(p for p in DOCS.iterdir() if p.is_dir() and re.match(r"\d\d-", p.name))
ADDRESS = re.compile(r"0x1[0-9a-f]{7}\b")
#: A page of docs/ named in the code.
CITED = re.compile(r"(?<![\w/])docs/\d\d-[\w-]+(?:\.md|/[\w/-]*(?:\.md)?)(?:#[\w-]+)?")
LONGEST = 3000  # words on a page written for people


def files(top: Path, *suffixes: str) -> list[Path]:
    """The files under `top`, never looking inside a build or a tool's directory."""
    out = []
    for here, dirs, names in os.walk(top):
        dirs[:] = [d for d in dirs if d not in SKIP]
        out += [Path(here, n) for n in names if n.endswith(suffixes)]
    return sorted(out)


def prose(path: Path) -> str:
    return re.sub(r"^\s*```.*?^\s*```", "", path.read_text(), flags=re.S | re.M)


def slug(heading: str) -> str:
    """The anchor GitHub gives a heading."""
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", heading)
    text = re.sub(r"[*`]", "", text).strip().lower()
    return re.sub(r"[^\w\- ]", "", text).replace(" ", "-")


@cache
def anchors(path: Path) -> set[str]:
    count: Counter = Counter()
    out = set()
    for heading in re.findall(r"^#{1,6} (.*)$", prose(path), flags=re.M):
        name = slug(heading)
        out.add(f"{name}-{count[name]}" if count[name] else name)
        count[name] += 1
    return out | set(re.findall(r'<a id="([^"]+)"', prose(path)))


def sections(path: Path) -> list[str]:
    return re.findall(r"^## (.*)$", prose(path), flags=re.M)


def pages(folder: Path) -> list[Path]:
    """What a folder holds for people: everything but its evidence and its history."""
    return [p for p in sorted(folder.glob("*.md")) if p.name not in ("evidence.md", "history.md")]


def broken(source: Path, target: str, base: Path) -> bool:
    path, _, anchor = target.partition("#")
    file = (base / path).resolve() if path else source
    if file.is_dir() and (file / "README.md").exists():
        file = file / "README.md"
    if not file.exists():
        return True
    return bool(anchor) and file.suffix == ".md" and anchor not in anchors(file)


def test_every_link_between_the_pages_resolves():
    bad = [f"{page.relative_to(ROOT)}: {target}"
           for page in files(ROOT, ".md")
           for target in re.findall(r"\]\(([^)\s]+)\)", prose(page))
           if not re.match(r"\w+:", target) and broken(page, target, page.parent)]
    assert not bad, "\n".join(bad)


def test_every_doc_the_code_cites_exists():
    code = [p for top in ("engine", "openparkan", "tests", "analysis")
            for p in files(ROOT / top, ".rs", ".py", ".wgsl")]
    bad = [f"{p.relative_to(ROOT)}: {target}"
           for p in code
           for target in CITED.findall(p.read_text())
           if broken(p, target, ROOT)]
    assert not bad, "\n".join(bad)


@pytest.mark.parametrize("folder", FOLDERS, ids=lambda p: p.name)
def test_a_page_and_its_evidence_have_the_same_sections(folder):
    pairs = [(folder / e.name, e) for e in folder.glob("evidence/*.md")]
    if (folder / "evidence.md").exists():
        pairs.append((folder / "README.md", folder / "evidence.md"))
    for page, evidence in pairs:
        assert page.exists(), f"{evidence.relative_to(ROOT)} has no page"
        shown = [s for s in sections(page) if s != "What isn't known"]
        assert shown == sections(evidence), page.relative_to(ROOT)


@pytest.mark.parametrize("folder", FOLDERS, ids=lambda p: p.name)
def test_a_page_for_people_is_short_and_leaves_the_addresses_to_its_evidence(folder):
    for page in pages(folder):
        text = prose(page)
        assert len(text.split()) <= LONGEST, f"{page.relative_to(ROOT)}: {len(text.split())} words"
        assert not ADDRESS.findall(text), page.relative_to(ROOT)


def test_nothing_is_struck_through():
    bad = [str(p.relative_to(ROOT)) for p in sorted(DOCS.rglob("*.md")) if "~~" in prose(p)]
    assert not bad, f"an answer replaces what it corrects; the old text goes to history.md: {bad}"


def test_an_address_is_filed_once_and_its_doc_exists():
    seen: Counter = Counter()
    for path in [ROOT / "analysis" / "known.toml", *sorted(DOCS.glob("*/references.toml"))]:
        for row in tomllib.loads(path.read_text())["entry"]:
            seen[row["module"].lower(), row["at"].lower()] += 1
            if row["doc"].startswith("docs/"):
                assert (ROOT / row["doc"]).exists(), f"{path.name}: {row['doc']}"
    assert not [k for k, n in seen.items() if n > 1]
