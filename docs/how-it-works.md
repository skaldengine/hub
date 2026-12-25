# How the Hub works

## What it stores

The folder is `%LOCALAPPDATA%\Skald Hub` in Windows and `~/.local/share/skald-hub` in Linux, or the one named by `--home` or `SKALD_HUB_HOME`.

| | |
|---|---|
| `versions/<version>/` | One whole engine. `hub.json` inside says which one, from when, and its checksum |
| `downloads/` | Downloads that are not finished. A `.part` file continues where it stopped. After two weeks without a change they are deleted |
| `backups/` | One ZIP per change of version, named after project, time and the version before. The Hub never deletes them |
| `projects.json` | The list of projects, when each was opened last, and the version of those whose `game.toml` names none |
| `settings.json` | Language, folder for new projects, whether to look for a new Hub |
| `cache/` | The last list of releases, so that the Hub works without a network |
| `logs/` | What the editor said, one file per project |

At its very first start the Hub reads the list of projects that the editor keeps. It never writes to it.

## How a version is installed

1. The list of releases comes from GitHub. A release counts if it holds a package of the engine: `skald-<version>-<system>.zip` or `.tar.gz`. `nightly` is a prerelease with that tag. If there is none, the Hub says so and goes on.
2. The checksum comes from `SHA256SUMS` of the release and from the digest that GitHub shows. If both exist they have to agree, if neither exists the version is not installed.
3. The Hub asks for the room it needs before it loads anything.
4. The file is loaded into `downloads/`. After an interruption it continues, three times by itself and later whenever you ask. The whole file is checked, also the part from an earlier time. If it is wrong, it is loaded again from the start, once.
5. All names in the archive are checked before the first file is written. A name that leads outside of the folder, a link, a name that Windows treats specially or a name that appears twice stops everything.
6. The archive is unpacked beside the other versions, into a folder with a name that begins with a dot. Only when it is complete does it get its real name. A half version is never listed and never started.

A version that is running is neither replaced nor removed. Two windows of the Hub do not work on the same version at the same time.

The checksum lies in the same release as the file. It protects from broken downloads and from a wrong file, not from somebody who can publish releases in the name of Skald.

## How a project remembers its version

If `game.toml` has a key `engine`, for example `engine = "0.3.0"`, that is the version. Engines up to 0.2.1 refuse keys they do not know, so the Hub writes this key only where it already exists. For all other projects it remembers the version in its own list.

When the version changes, the Hub

1. refuses if the old version is running,
2. packs the project into `backups/`, without `dist/`, `.git/` and `cache/`, but with `cache/saves/`, and reads the file back,
3. calls `skald upgrade` of the new version if that version has such a command,
4. writes the new version down.

If something fails before the last step, the project keeps its old version and the message names the backup.

## How the graphics card is checked

If a version of Skald is installed, its own `skald doctor` answers. Otherwise the Hub asks Vulkan itself for what the engine needs: Vulkan 1.3, mesh shaders and ray queries for 3D, less for 2D. It does that in a second process, so that a missing or crashing driver cannot take the window with it.

The window itself is drawn with OpenGL. It opens on computers that Skald does not run on, and can say why.

## Links under Learn

They are in [`learn.toml`](../learn.toml). The Hub loads that file from this repository once a day and has a copy inside for the time without a network. An entry has an `id`, a `group` (`start`, `make`, `look`, `help`), an `icon`, a `url` that begins with `https://`, and `title` and `about` in English and German. Entries the Hub does not understand are left out.

## Parts of the source

| | |
|---|---|
| `crates/core` | Everything the Hub can do. `command.rs` is the one list of commands behind window and command line |
| `crates/cli` | `skald-hub`, prints the answers as JSON |
| `crates/app` | `skald-hub-app`, the window, with egui over OpenGL |
| `crates/trial` | A small server that breaks downloads on purpose, an engine that only pretends, the tests with both, and `demo`, which takes the pictures |
| `texts/` | All texts in English and German |
| `packaging/` | The setup file for Windows and the archive for Linux |
