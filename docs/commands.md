# The commands

`skald-hub` does the same as the window, for the terminal, for scripts and for coding agents. Every command answers with JSON on the standard output. Progress and errors go to the error output. An error is one line that begins with `Error:`, and the program ends with 1. Without a command the window opens.

| Command | |
|---|---|
| `skald-hub list` | Installed versions and those that can be downloaded. `--refresh` asks GitHub now, otherwise an answer of the last ten minutes is good enough |
| `skald-hub install [VERSION]` | Downloads, checks and installs a version: `0.2.1`, `latest` (the default) or `nightly`. The same command continues a download that was interrupted |
| `skald-hub install … --parts PARTS` | Which programs for servers belong to it: `server-linux-x86_64`, `server-linux-aarch64`, `server-windows-x86_64`, separated by commas, or `none`. Without it you get what the package holds |
| `skald-hub install … --in FOLDER` | Puts the version into another folder, for example on another drive |
| `skald-hub part VERSION PART [--remove]` | Loads one of these programs later, or removes it |
| `skald-hub repair VERSION` | Compares every file with what was installed. If one is wrong or missing, the version is loaded again. `wrong` names the files |
| `skald-hub move VERSION FOLDER` | Moves a version into another folder, also onto another drive |
| `skald-hub discard VERSION` | Deletes what was loaded of a version whose download did not end |
| `skald-hub link FOLDER` | Puts a Skald on the list that the Hub did not install, for example one you built yourself. The Hub never changes or deletes it. A folder that holds versions of the Hub, for example from an old drive, works too |
| `skald-hub unlink FOLDER` | Takes such a folder off the list |
| `skald-hub terminal [PROJECT] [--version VERSION]` | Opens a terminal in the folder of a project, in which `skald` is the version of this project |
| `skald-hub storage` | How much room versions, downloads and backups take, and how much is free |
| `skald-hub remove VERSION` | Removes a version. It refuses while the version is running |
| `skald-hub kinds [--version VERSION]` | The templates that a version offers |
| `skald-hub new NAME [--title TITLE] [--kind KIND] [--in FOLDER] [--version VERSION] [--open]` | A new project from a template. `NAME` is the folder, `TITLE` what the game is called |
| `skald-hub projects` | The list of projects |
| `skald-hub add FOLDER` | Puts a project on the list |
| `skald-hub forget PROJECT` | Takes a project off the list. Its folder stays |
| `skald-hub open PROJECT` | Opens a project in the editor, with its own version, and waits until the window is there. If the editor ends before that, the error says how and with which last words of its log. In Linux, where the window cannot be seen, it waits five seconds |
| `skald-hub use PROJECT VERSION` | Gives a project another version, after a backup. Old games are brought up to date, and on the way back to an older version they become what they were. `converted` says whether files of the game changed for it |
| `skald-hub use PROJECT VERSION --dry` | Only lists the files of the game that would change, in `changes` |
| `skald-hub backup PROJECT` | Packs a project into a ZIP file |
| `skald-hub backups PROJECT` | The backups of a project, the newest first, each with the version it was made with |
| `skald-hub restore PROJECT [BACKUP]` | Brings a project back to a backup, the newest if none is named. What is in the folder now is backed up first, and `before` names that file. Works for a project whose folder is gone too |
| `skald-hub clean [--dry]` | Removes versions that no project on the list uses, except the newest and the nightly, and what is left of downloads. `--dry` only lists them |
| `skald-hub doctor` | Says whether this computer can run Skald, 2D and 3D apart, and with which version |
| `skald-hub update [--check]` | Updates the Hub itself |
| `skald-hub settings [--language en\|de] [--appearance system\|light\|dark] [--projects FOLDER] [--versions FOLDER] [--version VERSION\|newest] [--check-updates true\|false] [--fresh-nightly true\|false]` | Shows the settings, or changes them. `--versions` is where new versions go, `--version` the one for new projects, `--fresh-nightly` updates an installed nightly when the window opens |

A project in the answers has a key `2d`: `true`, `false`, or `null` if its first scene could not be read. `version` is the one it opens with, `kind` the template it was made from, if that is known, and `open` says whether an editor has it open right now.

`PROJECT` is a folder or the title of a project on the list. `skald-hub COMMAND --help` explains every argument.

## Examples

```sh
skald-hub install
skald-hub new mygame --kind platformer2d
skald-hub open mygame
```

```sh
skald-hub doctor
```

```json
{
  "verdict": "later",
  "says": "Not yet, but from Skald 0.3.",
  "2d": { "runs": "from", "version": "0.3.0" },
  "3d": { "runs": "soon" },
  "judged_for": "0.2.1",
  "versions": { "0.2.1": { "2d": false, "3d": false } },
  "card": { "name": "…", "driver": "…", "vulkan": "1.3.267", "missing": ["…"], "missing_for_2d": ["…"] },
  "computer": { "processor": "…", "memory_mb": 7900, "system": "…" }
}
```

`verdict` is one of

| | |
|---|---|
| `3d` | Everything runs |
| `2d` | Games in 2D run, games in 3D do not with the installed versions |
| `later` | Nothing runs with the installed versions, but another version can do it or will. `2d` and `3d` say which |
| `old_driver` | The driver offers no Vulkan 1.3. A newer one may help |
| `too_old` | The card lacks something that every version needs, even for 2D |
| `no_vulkan` | There is no driver with Vulkan |
| `software` | Only a slow replacement for a graphics card was found |

`2d` and `3d` have a key `runs`:

| | |
|---|---|
| `yes` | With the newest installed version. If none is installed, with the newest that can be downloaded |
| `with` | With the version in `version`. `installed` says whether it is already here |
| `from` | With no version that exists yet, but from `version` on |
| `soon` | It is being worked on, without a promise of a version |
| `driver` | Only with a proper driver |
| `never` | No |

`versions` gives the same answer for every version that is installed or can be downloaded. `card.missing` is what 3D lacks with `judged_for`, `card.missing_for_2d` what 2D lacks.

## Another place for the data

`--home FOLDER` or the variable `SKALD_HUB_HOME` gives the Hub a folder of its own for versions, settings, the list of projects and backups. It then touches nothing of the usual folder, and new projects go to `projects` inside of it. That is meant for tests, for agents and for a stick you carry around.
