# Skald Hub

Get [Skald](https://github.com/skaldengine/skald), keep it up to date and start your games, all in one window. Skald is a free game engine for 2D and 3D.

![The projects in the Skald Hub](docs/pictures/projects.png)

- **Three steps to your first game.** Install Skald, choose a template that already plays, change it in the editor.
- **Several versions side by side.** Every project keeps its own. Before you change it, the Hub shows which files of your game change, and makes a backup.
- **Installed the way you like it.** With or without the programs for servers, on any drive, checked and repaired with one click. An engine you built yourself works as well.
- **Backups come back.** One click brings a project back to how it was, and what you had until then is a backup too.
- **Says whether your PC can do it.** 2D and 3D apart, with which version of Skald, and what helps if something is missing.
- **Careful with downloads.** An interrupted download continues, every file is checked, and nothing half finished is ever started.
- **No administrator rights.** Everything belongs to you, and the Hub offers to remove versions that no project uses.
- **English and German, light and dark.**

| A new project | Installing a version |
|---|---|
| ![Choosing a template](docs/pictures/new.png) | ![Choosing version, parts and folder](docs/pictures/install.png) |

![Installed versions, one of them opened](docs/pictures/versions.png)

## Get it

From the [newest release](https://github.com/skaldengine/hub/releases/latest):

**Windows 10 and 11.** Run `skald-hub-<version>-windows-x86_64-setup.exe`. It installs for you only, with an entry in the start menu and an uninstaller. The program is not signed, so Windows may warn you: *More info*, then *Run anyway*. If the setup does not start on your PC, unpack `skald-hub-<version>-windows-x86_64.zip` and start `skald-hub-app.exe`. That one does not update itself.

**Linux.** Unpack `skald-hub-<version>-linux-x86_64.tar.gz` and run `./install.sh` in its folder. `./install.sh --remove` takes it away again. The engine has a package for Linux from version 0.3 on, and in the nightly.

## Without a window

Everything the window does is also a command that answers with JSON, for scripts and for coding agents:

```sh
skald-hub install
skald-hub new mygame --kind platformer2d
skald-hub open mygame
skald-hub backups mygame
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
