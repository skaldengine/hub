#!/bin/sh
set -eu

here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
data=${XDG_DATA_HOME:-"$HOME/.local/share"}
program="$HOME/.local/lib/skald-hub"
bin="$HOME/.local/bin"
entry="$data/applications/skald-hub.desktop"
icon="$data/icons/hicolor/scalable/apps/skald-hub.svg"

if [ "${1:-}" = "--remove" ]; then
    rm -f "$bin/skald-hub" "$bin/skald-hub-app" "$entry" "$icon"
    rm -f "$program/skald-hub" "$program/skald-hub-app" "$program/LICENSE" "$program/NOTICE"
    rmdir "$program" 2>/dev/null || true
    echo "The Skald Hub is removed. Versions, settings and backups are still in $data/skald-hub"
    exit 0
fi

mkdir -p "$program" "$bin" "$(dirname "$entry")" "$(dirname "$icon")"
for file in skald-hub skald-hub-app; do
    cp "$here/$file" "$program/.$file.new"
    chmod 755 "$program/.$file.new"
    mv -f "$program/.$file.new" "$program/$file"
    ln -sf "$program/$file" "$bin/$file"
done
cp "$here/LICENSE" "$here/NOTICE" "$program/"
cp "$here/skald-hub.svg" "$icon"
sed "s|^Exec=.*|Exec=\"$program/skald-hub-app\"|" "$here/skald-hub.desktop" >"$entry"

echo "The Skald Hub is installed. Open it from the menu of your desktop, or with $bin/skald-hub"
case ":$PATH:" in
*":$bin:"*) ;;
*) echo "The folder $bin is not in your PATH, so 'skald-hub' alone is not found yet." ;;
esac
