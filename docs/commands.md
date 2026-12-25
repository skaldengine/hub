# The commands

`skald-hub` does the same as the window, for the terminal, for scripts and for coding agents. Every command answers with JSON on the standard output. Progress and errors go to the error output. An error is one line that begins with `Error:`, and the program ends with 1. Without a command the window opens.

| Command | |
|---|---|
| `skald-hub list` | Installed versions and those that can be downloaded. `--refresh` asks GitHub now, otherwise an answer of the last ten minutes is good enough |
| `skald-hub install [VERSION]` | Downloads, checks and installs a version: `0.2.1`, `latest` (the default) or `nightly`. The same command continues a download that was interrupted |
| `skald-hub remove VERSION` | Removes a version. It refuses while the version is running |
| `skald-hub kinds [--version VERSION]` | The templates that a version offers |
| `skald-hub new NAME [--kind KIND] [--in FOLDER] [--version VERSION] [--open]` | A new project from a template |
| `skald-hub projects` | The list of projects |
| `skald-hub add FOLDER` | Puts a project on the list |
| `skald-hub forget PROJECT` | Takes a project off the list. Its folder stays |
| `skald-hub open PROJECT` | Opens a project in the editor, with its own version |
| `skald-hub use PROJECT VERSION` | Gives a project another version, after a backup |
| `skald-hub backup PROJECT` | Packs a project into a ZIP file |
| `skald-hub doctor` | Says whether this computer can run Skald |
| `skald-hub learn` | Links to documentation and examples |
| `skald-hub update [--check]` | Updates the Hub itself |
| `skald-hub settings [--language en\|de] [--projects FOLDER] [--check-updates true\|false]` | Shows the settings, or changes them |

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
  "verdict": "3d",
  "says": "Yes. 3D and 2D games run on this PC.",
  "card": { "name": "…", "driver": "…", "vulkan": "1.4.0", "missing": [] }
}
```

`verdict` is one of

| | |
|---|---|
| `3d` | Everything runs |
| `2d` | Games in 2D run, games in 3D do not |
| `old_driver` | The driver offers no Vulkan 1.3. A newer one may help |
| `too_old` | The card lacks something that even 2D needs |
| `no_vulkan` | There is no driver with Vulkan |
| `software` | Only a slow replacement for a graphics card was found |

## Another place for the data

`--home FOLDER` or the variable `SKALD_HUB_HOME` gives the Hub a folder of its own for versions, settings, the list of projects and backups. It then touches nothing of the usual folder, and new projects go to `projects` inside of it. That is meant for tests, for agents and for a stick you carry around.
