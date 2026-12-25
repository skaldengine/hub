# Building and releasing

```sh
cargo test --workspace
cargo build --release --workspace
python scripts/package.py
```

`scripts/package.py` writes the setup file (with [Inno Setup 6](https://jrsoftware.org/isinfo.php)) or the archive for Linux to `out/`. GitHub Actions does all of it on every push to `main` and keeps the files as artifacts of the run. Nothing is published by itself.

To publish:

1. Raise `version` in `Cargo.toml`, run `cargo update --workspace`, push, wait for the run.
2. Download the artifacts of that run: `gh run download RUN --dir out`.
3. Join the checksums: `cat out/*/SHA256SUMS-* > out/SHA256SUMS`.
4. `gh release create v0.1.0 out/SHA256SUMS out/*/skald-hub-*`.

The Hub finds its own updates by these names, so they have to stay:

| | |
|---|---|
| Windows | `skald-hub-<version>-windows-x86_64-setup.exe` |
| Linux | `skald-hub-<version>-linux-x86_64.tar.gz` |
| Checksums | `SHA256SUMS` |

In Windows the Hub starts the new setup file with `/SILENT /STARTHUB`, which closes the old window, replaces the programs and opens the new one. In Linux it replaces both programs in their folder.

To try the Hub with the engine that is really published, start the workflow *Build* by hand and tick *Also try the released engine*.

## Trying the window without touching your own data

```sh
skald-hub-app --home /tmp/hub
skald-hub-app --home /tmp/hub --page versions --lang de --size 1080x720 --shot picture.png
```
