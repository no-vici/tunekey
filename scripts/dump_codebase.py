#!/usr/bin/env python3
"""Dump the tunekey codebase into a single markdown file for review or LLM context."""
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "codebase_dump.md"
SKIP_DIRS = {"target", ".git", "node_modules"}
INCLUDE_EXTS = {".rs", ".toml", ".md", ".tex", ".lua", ".sh", ".py", ".svg"}

def main() -> None:
    files = []
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for name in sorted(filenames):
            p = Path(dirpath) / name
            if p == OUT:
                continue
            if p.suffix in INCLUDE_EXTS:
                files.append(p)

    with OUT.open("w", encoding="utf-8") as out:
        out.write("# tunekey Codebase Dump\n\n")
        for p in files:
            rel = p.relative_to(ROOT)
            lang = p.suffix.lstrip(".")
            out.write(f"## `{rel}`\n\n```{lang}\n")
            out.write(p.read_text(encoding="utf-8", errors="replace"))
            out.write("\n```\n\n")

    print(f"Wrote {len(files)} files to {OUT}")

if __name__ == "__main__":
    main()
