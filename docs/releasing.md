# Building and releasing

```sh
cargo test --workspace
cargo build --release --workspace
python scripts/package.py
```

`scripts/package.py` writes the setup file (with [Inno Setup 6](https://jrsoftware.org/isinfo.php)) and the same programs as a zip, or the archive for Linux, to `out/`. A fresh Windows has no runtime of Visual C++, so the programs contain it (`.cargo/config.toml`), and the script stops if one of them needs a file that Windows does not bring along. GitHub Actions does all of it on every push to `main` and keeps the files as artifacts of the run. Nothing is published by itself.

To publish:

1. Raise `version` in `Cargo.toml`, run `cargo update --workspace`, push, wait for the run.
2. Download the artifacts of that run: `gh run download RUN --dir out`.
3. Join the checksums: `cat out/*/SHA256SUMS-* > out/SHA256SUMS`.
4. `gh release create v0.1.0 out/SHA256SUMS out/*/skald-hub-*`.

If a new version of Skald needs less or more from a graphics card, add an entry to `needs.toml` on `main`. No release of the Hub is needed for that.

The Hub finds its own updates by these names, so they have to stay:

| | |
|---|---|
| Windows | `skald-hub-<version>-windows-x86_64-setup.exe` |
| Windows, without setup | `skald-hub-<version>-windows-x86_64.zip`, which the Hub itself never loads |
| Linux | `skald-hub-<version>-linux-x86_64.tar.gz` |
| Checksums | `SHA256SUMS` |

In Windows the Hub starts the new setup file with `/SILENT /STARTHUB`, which closes the old window, replaces the programs and opens the new one. In Linux it replaces both programs in their folder. `scripts/try_update.ps1` and `scripts/try_update.sh` prove it in every run: they install the package, offer a next version from a small server, first with a wrong checksum and then with the right one, and compare the programs.

To try the Hub with the engine that is really published, start the workflow *Build* by hand and tick *Also try the released engine*.

## Trying the window without touching your own data

```sh
skald-hub-app --home /tmp/hub
skald-hub-app --home /tmp/hub --page versions --lang de --size 1200x820 --shot picture.png
```

With `--shot` the window stays outside of the screen in Windows. `--down 400` scrolls the page first, `--dialog use` opens a question: `remove`, `notes`, `use`, `backups`, `restore` or `clean`.

```sh
skald-hub-app --home /tmp/hub --film frames --steps "20 90x163 40 ~500x300 20"
ffmpeg -framerate 60 -i frames/%04d.png -pix_fmt yuv420p film.mp4
```

`--film` writes every frame of a little play into a folder, sixty for a second. In `--steps` a number waits that many frames, `90x163` moves the mouse there and clicks, `~500x300` only moves it.
