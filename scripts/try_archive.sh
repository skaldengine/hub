#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
place=$(mktemp -d)
trap 'rm -rf "$place"' EXIT
export HOME="$place/home"
export XDG_DATA_HOME="$HOME/.local/share"
mkdir -p "$HOME" "$place/unpacked"
tar xzf "$root"/out/skald-hub-*-linux-x86_64.tar.gz -C "$place/unpacked"
sh "$place"/unpacked/*/install.sh
"$HOME/.local/bin/skald-hub" settings | grep -q "$XDG_DATA_HOME/skald-hub"
grep -q "^Exec=\"$HOME/.local/lib/skald-hub/skald-hub-app\"" "$XDG_DATA_HOME/applications/skald-hub.desktop"
sh "$place"/unpacked/*/install.sh --remove
test ! -e "$HOME/.local/bin/skald-hub"
test ! -e "$HOME/.local/lib/skald-hub"
test -d "$XDG_DATA_HOME/skald-hub"
echo "the archive installs and removes itself"
