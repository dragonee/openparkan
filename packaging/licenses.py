"""The licences of the crates a release is built from, as one text: most of them ask for
theirs to go with the binary. Run from the repository; writes to the file it is given."""

import json
import subprocess
import sys
from pathlib import Path

NAMES = ("license", "licence", "copying", "notice", "copyright")


def main(out: str) -> None:
    manifest = Path(__file__).resolve().parent.parent / "engine" / "Cargo.toml"
    command = ["cargo", "metadata", "--locked", "--format-version", "1", "--manifest-path", str(manifest)]
    packages = json.loads(subprocess.run(command, check=True, capture_output=True).stdout)["packages"]
    parts = ["openparkan is built from the crates below, each under the licence it names.\n"]
    for p in sorted((p for p in packages if p["source"]), key=lambda p: (p["name"], p["version"])):
        parts.append(f"{'=' * 80}\n{p['name']} {p['version']}: {p['license'] or 'see below'}\n{p['repository'] or ''}\n")
        files = sorted(Path(p["manifest_path"]).parent.iterdir())
        for f in files:
            if f.is_file() and f.name.lower().startswith(NAMES):
                parts.append(f"--- {f.name}\n\n{f.read_text(encoding='utf-8', errors='replace').strip()}\n")
    Path(out).write_text("\n".join(parts), encoding="utf-8")


if __name__ == "__main__":
    main(sys.argv[1])
