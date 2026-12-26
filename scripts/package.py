import hashlib
import io
import re
import subprocess
import sys
import tarfile
import zipfile
from pathlib import Path

from imports import check

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "out"
INNO = [Path(r"C:\Program Files (x86)\Inno Setup 6\ISCC.exe"), Path(r"C:\Program Files\Inno Setup 6\ISCC.exe")]


def version():
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    return re.search(r'^version = "([^"]+)"', text, re.M).group(1)


def windows(v):
    name = f"skald-hub-{v}-windows-x86_64"
    programs = [ROOT / "target/release" / p for p in ("skald-hub-app.exe", "skald-hub.exe")]
    for program in programs:
        check(program)
    with zipfile.ZipFile(OUT / f"{name}.zip", "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for program in programs:
            archive.write(program, f"{name}/{program.name}")
        for text in ("LICENSE", "NOTICE"):
            archive.write(ROOT / text, f"{name}/{text}.txt")
    tool = next((p for p in INNO if p.is_file()), None)
    if tool is None:
        sys.exit("Inno Setup 6 is missing: https://jrsoftware.org/isinfo.php")
    subprocess.run([tool, "/Q", f"/DVersion={v}", ROOT / "packaging/windows/hub.iss"], check=True)
    return [OUT / f"{name}-setup.exe", OUT / f"{name}.zip"]


def linux(v):
    name = f"skald-hub-{v}-linux-x86_64"
    files = [
        ("target/release/skald-hub", 0o755),
        ("target/release/skald-hub-app", 0o755),
        ("packaging/linux/install.sh", 0o755),
        ("packaging/linux/skald-hub.desktop", 0o644),
        ("packaging/linux/README.txt", 0o644),
        ("LICENSE", 0o644),
        ("NOTICE", 0o644),
    ]
    files = [(Path(p).name, ROOT / p, mode) for p, mode in files]
    files.append(("skald-hub.svg", ROOT / "assets/icon.svg", 0o644))
    to = OUT / f"{name}.tar.gz"
    with tarfile.open(to, "w:gz", compresslevel=9) as archive:
        for file, source, mode in files:
            data = source.read_bytes()
            info = tarfile.TarInfo(f"{name}/{file}")
            info.size, info.mode, info.mtime = len(data), mode, int(source.stat().st_mtime)
            archive.addfile(info, io.BytesIO(data))
    return [to]


def main():
    OUT.mkdir(exist_ok=True)
    v = version()
    files = windows(v) if sys.platform == "win32" else linux(v)
    sums = ""
    for file in files:
        total = hashlib.sha256(file.read_bytes()).hexdigest()
        sums += f"{total} *{file.name}\n"
        print(f"{file.name}: {file.stat().st_size / 1e6:.1f} MB, {total}")
    system = "windows" if sys.platform == "win32" else "linux"
    (OUT / f"SHA256SUMS-{system}").write_text(sums, encoding="utf-8", newline="\n")


main()
