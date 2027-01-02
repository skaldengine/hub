# How the Hub works

## What it stores

The folder is `%LOCALAPPDATA%\Skald Hub` in Windows and `~/.local/share/skald-hub` in Linux, or the one named by `--home` or `SKALD_HUB_HOME`.

| | |
|---|---|
| `versions/<version>/` | One whole engine. `hub.json` inside says which one, from when, and its checksum. `hub-files.json` holds the checksum of every file |
| `places.json` | Other folders with versions, and engines that the Hub did not install |
| `downloads/` | Downloads that are not finished. A `.part` file continues where it stopped. After two weeks without a change they are deleted |
| `backups/` | One ZIP per change of version, named after project, time and the version before. The comment of the ZIP holds the folder of the project, so two projects of the same name keep theirs apart. The Hub never deletes them |
| `projects.json` | The list of projects, when each was opened last, and the version of those whose `game.toml` names none |
| `settings.json` | Language, appearance, folders for new projects and versions, the version for new projects, which parts to install, whether to look for a new Hub and a new nightly |
| `cache/` | The last list of releases with their notes, and the list of what each version needs, so that the Hub works without a network. `window.json` is the size of the window |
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

### Parts

The package holds the editor, the engine and three programs for servers, which only games need that run online on a server of their own. Whoever leaves them out saves about 170 of 520 MB. They are skipped while unpacking, so the download stays as large as it is. Each of them is also a file of the release, and that is what the Hub loads if you want one later. The nightly has to be up to date for this, because server and engine have to be from the same day.

### Other folders

A version can lie in any folder, also on another drive. The Hub finds it through `places.json`. If that drive is not there, the folder is shown as missing and comes back with the drive. Moving a version renames its folder. Onto another drive the Hub copies everything first and removes the old folder only then. The uninstaller removes versions in the usual folder only.

A Skald of your own, for example one you built yourself, only stands on the list. `skald --version` says what it is called. The Hub neither changes nor deletes it, and new projects take it only if you choose it.

### Repair

*Check and repair* compares every file with `hub-files.json`. If one is wrong or missing, the whole version is loaded and installed again, with the same parts and in the same folder. Versions that an older Hub installed have no such list and are loaded again at once.

The checksum lies in the same release as the file. It protects from broken downloads and from a wrong file, not from somebody who can publish releases in the name of Skald.

## How a project remembers its version

If `game.toml` has a key `engine`, for example `engine = "0.3.0"`, that is the version. Every engine before 0.3.0 refuses keys it does not know, so the Hub writes this key only where it already exists, and removes it when a project goes back to one of those. The first nightly wrote the number of the last release into it, so the Hub replaces that with `nightly`. If the key names a version before 0.3.0, the project comes from a nightly and opens with it. For all other projects it remembers the version in its own list.

When the version changes, the Hub

1. refuses if the old version is running,
2. packs the project into `backups/`, without `dist/`, `.git/` and `cache/`, but with `cache/saves/`, and reads the file back,
3. calls `skald upgrade --packages` of the new version if that version has such a command, so the game also gets the packages that the engine no longer brings itself. If only the old version has it, for example on the way from 0.3 to 0.2.2, the old one calls `skald upgrade --undo` until nothing is left to take back,
4. writes the new version down.

If something fails before the last step, the project keeps its old version and the message names the backup.

Before that, the window shows which files of the game would change. The answer comes from `skald upgrade --dry` of the new version. A version without that command changes nothing, and the list stays empty.

## How a backup comes back

1. What is in the folder now is packed into `backups/`, like before a change of version.
2. The backup is unpacked beside the project and read completely. If anything is wrong with it, nothing has happened yet.
3. The files of the game change places with those of the backup. `dist/`, `.git/` and what Skald can make again in `cache/` stay where they are.
4. The project gets the version that the backup was made with.

If the folder is gone, steps 1 and 3 fall away and the project appears where it was.

## Which versions are not used

A version counts as used if a project on the list opens with it. The newest one, the nightly and engines that the Hub did not install always stay. *Clean up* removes the rest after a question, and with it what is left of downloads that nobody has continued for a minute.

## How the graphics card is checked

The answer belongs to a version of Skald, because a newer one may need less. 2D and 3D are judged apart.

1. An installed version answers for itself: `skald doctor` lists what the card lacks for 3D (`missing`) and for 2D (`missing_for_2d`). The Hub asks the four newest.
2. For all other versions there is [`needs.toml`](../needs.toml). An entry says what 2D (`flat`) and 3D (`solid`) need `from` a version on. A version without an entry has the needs of the one before it. `[later]` is what is being worked on: if a card can do that, the Hub says so instead of a plain no. The Hub loads this file from this repository once a day and has a copy inside, so a new version of Skald brings its own rules and the Hub needs no update.
3. What the card can do the Hub asks Vulkan itself, in a second process, so that a missing or crashing driver cannot take the window with it. The names in `needs.toml` are `Vulkan 1.3`, extensions such as `VK_KHR_ray_query`, and features written like `shader_int64`. Names the Hub does not know count as fulfilled.

*Too old* is said only if no entry and not even `[later]` fits. Versions can be installed and projects created on every computer. Templates that will not run are marked, not hidden.

*Copy the details* holds the card, its driver, the processor, memory and the version of the system. No name, no path, no address.

The window itself is drawn with OpenGL. It opens on computers that Skald does not run on, and can say why.

## The window

The Hub draws its own bar. In Windows the window keeps its system frame and only the title is taken away (`crates/app/src/bar/windows.rs`): shadow, round corners, snapping, the menu at the maximise button and the edges for resizing come from Windows. In Linux the Hub does without a frame if a desktop is running that can move and resize such a window, otherwise the frame of the window manager stays.

The colours, the typeface [Host Grotesk](https://github.com/Element-Type/HostGrotesk) and the buttons come from [skaldengine.dev](https://skaldengine.dev), the layout does not: the pages stand at the left, projects and versions are lists. `assets/kinds` holds one still of every template, taken from the template itself.

The picture of a project is the one that its editor made last, then the one of the template it came from. It is loaded in the size that is shown.

Light and dark are two palettes in `crates/app/src/theme/colors.rs`. A test makes sure that every text has a contrast of at least 4.5 to 1. *System* follows Windows while the Hub is running. In Linux it is dark, because there is no common way to ask.

Everything that moves is in `crates/app/src/motion.rs`: pages and dialogs that arrive, rows that glide to their new place, details that unfold. Only the drawing moves, a click counts where the thing will stand. Nothing takes longer than about half a second, and then the window draws nothing more until something happens. If animations are switched off in Windows, the Hub has none either.

*What is new* shows the notes of the release from GitHub. Links open in the browser if they begin with `https://`.

## Parts of the source

| | |
|---|---|
| `crates/core` | Everything the Hub can do. `command.rs` is the one list of commands behind window and command line |
| `crates/cli` | `skald-hub`, prints the answers as JSON |
| `crates/app` | `skald-hub-app`, the window, with egui over OpenGL |
| `crates/trial` | A small server that breaks downloads on purpose, an engine that only pretends, the tests with both, and `demo`, which takes the pictures |
| `texts/` | All texts in English and German |
| `packaging/` | The setup file for Windows and the archive for Linux |
