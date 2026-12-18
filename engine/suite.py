#!/usr/bin/env python3
"""The engine's tests in tiers, by what each test costs.

    python3 engine/suite.py quick    [FILTER...]  unit tests, and every install test under 5 s
    python3 engine/suite.py changed  [FILTER...]  quick, over the crates a change since main reaches
    python3 engine/suite.py slow     [FILTER...]  the install tests over 5 s, but the winnable ones
    python3 engine/suite.py winnable [NAME...]    the missions played to their end, winnable::
    python3 engine/suite.py full     [FILTER...]  all of it, `-- --include-ignored`
    python3 engine/suite.py time                  every test with its time, kept for quick and slow

Options, before the tier: `--threads N` for libtest's `--test-threads`; `--over S` moves the
line between quick and slow (5 s); `--since REF` is what `changed` compares with (main).

The install tests are `#[ignore]`d and run against the game (engine/README.md, Checks), so
every tier but `changed` asks for them.  Which ones are slow is measured, not declared: `time`
runs every test binary with libtest's own clock and writes the main checkout's
`.cache/test-times.tsv`, which git ignores, as the times are this machine's.  Until it has run,
the modules that play whole missions -- saves::, smoke:: and winnable:: -- stand in for the
list; they held 51 of the 73 tests over 5 s and three quarters of the time when it was made.

`winnable::` is a tier of its own, which no other tier but `full` runs, whatever its filter:
it plays missions to their end, one of them for an hour and fifty minutes of game time, and
is run once on a tree that has stopped moving -- in a round, by the coordinator, after every
branch has landed.  quick, slow and winnable together are full.  Its NAME narrows it to the
tests whose names start so: `winnable c04_m01` runs the three `winnable::c04_m01_...`.

`changed` reads the crates as cargo does: a change under a crate tests it and every crate that
depends on it, a change to the workspace's Cargo files tests them all, and a change elsewhere
-- the docs, engine/README.md -- tests nothing.

This runs on any Python from 3.9 and needs nothing beside it.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import time
from pathlib import Path

ENGINE = Path(__file__).resolve().parent
ROOT = ENGINE.parent
PLAYING = ("saves::", "smoke::", "winnable::")
WINNABLE = "winnable::"  # its own tier: see the docstring


def git(*args: str) -> str:
    return subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, text=True,
                          check=True).stdout


def main_checkout() -> Path:
    """The checkout whose .cache a worktree shares: the one that holds the repository."""
    try:
        return Path(git("rev-parse", "--path-format=absolute", "--git-common-dir").strip()).parent
    except (subprocess.CalledProcessError, FileNotFoundError):
        return ROOT


TIMES = main_checkout() / ".cache" / "test-times.tsv"


def slow_tests(over: float) -> tuple[list[str], bool]:
    """The names quick skips, and whether they were measured."""
    if TIMES.exists():
        names = set()
        for line in TIMES.read_text().splitlines():
            if line and not line.startswith("#"):
                seconds, _, name = line.split("\t", 2)
                if float(seconds) > over:
                    names.add(name)
        return sorted(names), True
    return list(PLAYING), False


def crates() -> tuple[dict[str, Path], dict[str, set[str]]]:
    """Each workspace crate's directory, and the crates that depend on it."""
    meta = json.loads(subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=ENGINE,
        capture_output=True, text=True, check=True).stdout)
    where = {p["name"]: Path(p["manifest_path"]).parent for p in meta["packages"]}
    users: dict[str, set[str]] = {n: set() for n in where}
    for p in meta["packages"]:
        for d in p["dependencies"]:
            if d["name"] in where:
                users[d["name"]].add(p["name"])
    return where, users


def changed_crates(since: str) -> tuple[list[str], str]:
    base = git("merge-base", "HEAD", since).strip()
    files = set(git("diff", "--name-only", base, "--", "engine").split())
    files |= set(git("ls-files", "--others", "--exclude-standard", "--", "engine").split())
    where, users = crates()
    hit: set[str] = set()
    for f in files:
        path = (ROOT / f).resolve()
        owner = [n for n, d in where.items() if d.resolve() in path.parents]
        if owner:
            hit.add(owner[0])
        elif path.name in ("Cargo.toml", "Cargo.lock") or ".cargo" in path.parts:
            return sorted(where), base
    grew = True
    while grew:
        grew = False
        for n in list(hit):
            if not users[n] <= hit:
                hit |= users[n]
                grew = True
    return sorted(hit), base


def cargo_test(label: str, packages: list[str], libtest: list[str], threads: int | None,
               shown: str) -> int:
    cmd = ["cargo", "test", "--release"]
    cmd += [f"-p={p}" for p in packages] if packages else ["--workspace"]
    cmd += ["--", *libtest]
    if threads:
        cmd.append(f"--test-threads={threads}")
    where = " ".join(f"-p {p}" for p in packages) if packages else "--workspace"
    print(f"suite {label}: cargo test --release {where} -- {shown}"
          + (f" --test-threads={threads}" if threads else ""), flush=True)
    began = time.time()
    code = subprocess.run(cmd, cwd=ENGINE).returncode
    print(f"suite {label}: {time.time() - began:.0f} s, {'passed' if code == 0 else 'FAILED'}")
    return code


def skips(over: float) -> tuple[list[str], str]:
    slow, measured = slow_tests(over)
    slow = [n for n in slow if WINNABLE not in n]
    args = [a for name in [*slow, WINNABLE] for a in ("--skip", name)]
    what = (f"{WINNABLE} and {len(slow)} other tests over {over:g} s skipped, from {TIMES}"
            if measured else
            f"skipping {', '.join(PLAYING)} (no {TIMES} yet: `suite.py time` measures it)")
    return args, what


def tier_quick(a, packages: list[str] | None = None, label: str = "quick") -> int:
    args, what = skips(a.over)
    shown = " ".join(["--include-ignored", *a.filter, f"[{what}]"])
    return cargo_test(label, packages or [], ["--include-ignored", *a.filter, *args],
                      a.threads, shown)


def tier_changed(a) -> int:
    hit, base = changed_crates(a.since)
    if not hit:
        print(f"suite changed: no crate changed since {base[:10]} ({a.since}): nothing to test")
        return 0
    print(f"suite changed: since {base[:10]} ({a.since}): {', '.join(hit)}")
    return tier_quick(a, hit, "changed")


def tier_slow(a) -> int:
    slow, measured = slow_tests(a.over)
    if a.filter:
        slow = [n for n in slow if any(f in n for f in a.filter)] if measured else a.filter
    slow = [n for n in slow if WINNABLE not in n]
    if not slow:
        print("suite slow: none of the slow tests matches"
              + (f" ({WINNABLE} is a tier of its own: suite.py winnable)"
                 if any(WINNABLE.startswith(f) or f.startswith(WINNABLE) for f in a.filter)
                 else ""))
        return 0
    return cargo_test("slow", [], ["--ignored", *slow, "--skip", WINNABLE], a.threads,
                      f"--ignored [{len(slow)} slow tests] --skip {WINNABLE}")


def tier_winnable(a) -> int:
    names = [f if f.startswith(WINNABLE) else WINNABLE + f for f in a.filter] or [WINNABLE]
    return cargo_test("winnable", [], ["--ignored", *names], a.threads,
                      " ".join(["--ignored", *names]))


def tier_full(a) -> int:
    return cargo_test("full", [], ["--include-ignored", *a.filter], a.threads,
                      " ".join(["--include-ignored", *a.filter]))


def tier_time(a) -> int:
    """Every test binary, as cargo would run them, with libtest's JSON and its per-test clock."""
    built = subprocess.run(
        ["cargo", "test", "--release", "--workspace", "--no-run", "--message-format=json"],
        cwd=ENGINE, capture_output=True, text=True)
    if built.returncode:
        sys.stderr.write(built.stderr)
        return built.returncode
    binaries = []
    for line in built.stdout.splitlines():
        m = json.loads(line)
        if m.get("reason") == "compiler-artifact" and m.get("executable") and m["profile"]["test"]:
            binaries.append((m["target"]["name"], Path(m["manifest_path"]).parent,
                             m["executable"]))
    rows, failed = [], []
    began = time.time()
    for name, crate, exe in binaries:
        cmd = [exe, "--include-ignored", "-Z", "unstable-options", "--format", "json",
               "--report-time"]
        if a.threads:
            cmd.append(f"--test-threads={a.threads}")
        env = dict(os.environ, RUSTC_BOOTSTRAP="1", CARGO_MANIFEST_DIR=str(crate))
        t = time.time()
        out = subprocess.run(cmd, cwd=crate, env=env, capture_output=True, text=True)
        n = 0
        for line in out.stdout.splitlines():
            if not line.startswith("{"):
                continue
            ev = json.loads(line)
            if ev.get("type") == "test" and ev.get("event") in ("ok", "failed"):
                rows.append((float(ev.get("exec_time", 0.0)), f"{crate.name}/{name}", ev["name"]))
                n += 1
                if ev["event"] == "failed":
                    failed.append(ev["name"])
        print(f"  {crate.name}/{name}: {n} tests, {time.time() - t:.0f} s", flush=True)
    rows.sort(reverse=True)
    TIMES.parent.mkdir(parents=True, exist_ok=True)
    with open(TIMES, "w") as f:
        f.write(f"# engine/suite.py time, {time.strftime('%Y-%m-%d %H:%M')}, "
                f"{os.cpu_count()} processors: seconds, binary, test\n")
        for seconds, binary, test in rows:
            f.write(f"{seconds:.2f}\t{binary}\t{test}\n")
    total = sum(r[0] for r in rows)
    over = [r for r in rows if r[0] > a.over]
    print(f"\n{len(rows)} tests in {time.time() - began:.0f} s; their own times sum to "
          f"{total:.0f} s, {len(over)} of them over {a.over:g} s summing to "
          f"{sum(r[0] for r in over):.0f} s.  Written to {TIMES}.  The slowest:")
    for seconds, binary, test in rows[:15]:
        print(f"  {seconds:7.1f} s  {binary}  {test}")
    if failed:
        print(f"\n{len(failed)} FAILED: " + ", ".join(failed))
    return 1 if failed else 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(prog="suite.py", description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--threads", type=int, help="libtest's --test-threads")
    ap.add_argument("--over", type=float, default=5.0, help="seconds that make a test slow (5)")
    ap.add_argument("--since", default="main", help="what `changed` compares with (main)")
    ap.add_argument("tier", choices=("quick", "changed", "slow", "winnable", "full", "time"))
    ap.add_argument("filter", nargs="*", help="libtest name filters, as cargo test takes them")
    a = ap.parse_args(argv)
    return globals()[f"tier_{a.tier}"](a)


if __name__ == "__main__":
    sys.exit(main())
