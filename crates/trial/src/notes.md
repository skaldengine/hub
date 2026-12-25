Skald repairs what did not work before and brings four more kinds of games. If you have an older version, take this one.

> **This is an early alpha.** Formats can still change between versions. Keep your game in version control.

## Start

1. Download the archive and unpack it.
2. Double click `skald.exe`. The start window creates a project, or opens one you have.
3. Or on the command line, see [First steps](https://skaldengine.github.io/skald/docs/getting-started.html):

```sh
skald new mygame --kind platformer
skald --game mygame play
```

## Fixed

- **Building a game**: `skald build` failed for games with a navigation mesh and characters, for example a new arena shooter
- **Models that were too coarse**: trees and animals lost their shape although graphics memory was still free
- Traffic no longer jams at junctions
  - Cars pass parked cars
  - Characters find their way around closed doors

### Games to try

| Game | Download | |
|---|---|---|
| **Weltenflug** | `skald-weltenflug.zip` | A camera flight through a valley, a village and a castle |
| **Winterwacht** | `skald-winterwacht.zip` | A short story with a boss fight |

---

Thank you for trying it.
