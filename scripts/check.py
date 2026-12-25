import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MOST_LINES, MOST_COLUMNS = 300, 120
SOURCES = {".rs", ".py", ".sh", ".toml", ".yml", ".iss"}
WITH_HELP = {"crates/core/src/command.rs", "crates/cli/src/main.rs"}


def comments(name, lines):
    for i, line in enumerate(lines, 1):
        text = line.strip()
        if not text.startswith("//") or text.startswith("// SAFETY"):
            continue
        if text.startswith("///") and name in WITH_HELP:
            continue
        yield f"{name}:{i}: a comment, move it to docs/"


def check(name):
    path = ROOT / name
    lines = path.read_text(encoding="utf-8-sig").splitlines()
    if len(lines) > MOST_LINES and path.suffix != ".toml":
        yield f"{name}: {len(lines)} lines, at most {MOST_LINES}"
    texts = name.startswith("texts/") or path.suffix == ".iss"
    for i, line in enumerate(lines, 1):
        if len(line) > MOST_COLUMNS and not texts:
            yield f"{name}:{i}: {len(line)} columns, at most {MOST_COLUMNS}"
    if path.suffix == ".rs":
        yield from comments(name, lines)


def main():
    listed = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=True).stdout
    names = [n for n in listed.splitlines() if Path(n).suffix in SOURCES and (ROOT / n).is_file()]
    wrong = [w for n in names for w in check(n)]
    print("\n".join(wrong) or f"{len(names)} files are fine")
    sys.exit(bool(wrong))


main()
