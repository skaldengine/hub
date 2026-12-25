# Skald Hub

Get [Skald](https://github.com/skaldengine/skald), keep it up to date and start your games, all in one window. Skald is a free game engine for 2D and 3D.

![The projects in the Skald Hub](docs/pictures/projects.png)

- **Three steps to your first game.** Install Skald, choose a template that already plays, change it in the editor.
- **Several versions side by side.** Every project keeps its own. When you change it, the Hub makes a backup first.
- **Says whether your PC can do it.** Which graphics card, which driver, 3D or only 2D, and what to do if something is missing.
- **Careful with downloads.** An interrupted download continues, every file is checked, and nothing half finished is ever started.
- **No administrator rights.** Everything belongs to you and lies in one folder.
- **English and German**, and usable with the keyboard alone.

| A new project | Versions |
|---|---|
| ![Choosing a template](docs/pictures/new.png) | ![Installed and available versions](docs/pictures/versions.png) |

## Get it

There is no release yet. Until then the finished files hang on every successful run of [Build](https://github.com/skaldengine/hub/actions/workflows/build.yml): open the newest one, scroll to *Artifacts* and sign in to GitHub to download.

**Windows 10 and 11.** Run `skald-hub-<version>-windows-x86_64-setup.exe`. It installs for you only, with an entry in the start menu and an uninstaller. The program is not signed, so Windows may warn you: *More info*, then *Run anyway*.

**Linux.** Unpack `skald-hub-<version>-linux-x86_64.tar.gz` and run `./install.sh` in its folder. `./install.sh --remove` takes it away again. The Hub runs in Linux, but there is no package of the engine for Linux yet.

## Without a window

Everything the window does is also a command that answers with JSON, for scripts and for coding agents:

```sh
skald-hub install
skald-hub new mygame --kind platformer2d
skald-hub open mygame
skald-hub doctor
```

[All commands](docs/commands.md)

## Build it

Rust is all you need. The window uses [egui](https://github.com/emilk/egui) over OpenGL, so it also opens on computers that Skald itself does not run on.

```sh
cargo run -p skald-hub-app
cargo test --workspace
```

[How it works](docs/how-it-works.md) says what the Hub stores, how it checks downloads and how a project remembers its version. [Building and releasing](docs/releasing.md) is about the setup file and the archive.

## Licence

[Apache 2.0](LICENSE). The code for downloads follows the design of the [Vibe Games Launcher](https://github.com/vibec-studios/vibe-games-launcher), see [NOTICE](NOTICE).
