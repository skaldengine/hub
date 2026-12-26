#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
home=$(mktemp -d)
export XDG_CURRENT_DESKTOP=test
openbox &
manager=$!
"$root/target/release/skald-hub-app" --home "$home" --size 1000x700 &
app=$!
trap 'kill "$app" "$manager" 2>/dev/null; rm -rf "$home"' EXIT
place() {
    eval "$(xdotool getwindowgeometry --shell "$window")"
}
say() {
    place
    echo "$1: $X $Y $WIDTH $HEIGHT"
}
must() {
    test "$@" || {
        echo "that is wrong: $*"
        exit 1
    }
}
drag() {
    xdotool mousemove "$1" "$2" sleep 0.3 mousedown 1 sleep 0.3
    for step in 1 2 3 4 5; do
        xdotool mousemove_relative -- $(($3 / 5)) $(($4 / 5)) sleep 0.1
    done
    xdotool sleep 0.3 mouseup 1 sleep 0.7
}
window=
for try in $(seq 60); do
    window=$(timeout 5 xdotool search --onlyvisible --name '^Skald Hub$' 2>/dev/null | head -1) || true
    test -z "$window" || break
    sleep 1
done
must -n "$window"
sleep 3
timeout 10 xdotool windowactivate --sync "$window" || true
say start
x=$X y=$Y wide=$WIDTH
drag $((X + 500)) $((Y + 15)) 100 50
say moved
must "$X" -gt $((x + 50))
must "$Y" -gt $((y + 20))
must "$WIDTH" = "$wide"
drag $((X + WIDTH - 2)) $((Y + 350)) -100 0
say narrower
must "$WIDTH" -lt $((wide - 50))
small=$WIDTH
xdotool mousemove $((X + 500)) $((Y + 15)) sleep 0.3 click --repeat 2 --delay 120 1 sleep 1.5
say large
must "$WIDTH" = 1600
must "$HEIGHT" = 1000
xdotool mousemove 1531 17 sleep 0.3 click 1 sleep 1.5
say small
must "$WIDTH" = "$small"
xdotool mousemove $((X + WIDTH - 20)) $((Y + 17)) sleep 0.3 click 1
wait "$app"
trap 'kill "$manager" 2>/dev/null; rm -rf "$home"' EXIT
echo "the own bar moves, resizes, enlarges, restores and closes the window"
