#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
place=$(mktemp -d)
server=
trap 'test -z "$server" || kill "$server"; rm -rf "$place"' EXIT
export HOME="$place/home" XDG_DATA_HOME="$place/home/.local/share"
export SKALD_HUB_HOME="$place/hub" SKALD_HUB_SERVER="http://127.0.0.1:8377"
programs="$HOME/.local/lib/skald-hub"
hub="$HOME/.local/bin/skald-hub"
name=skald-hub-9.0.0-linux-x86_64
mkdir -p "$HOME" "$place/new" "$place/out"
tar xzf "$root"/out/skald-hub-*-linux-x86_64.tar.gz -C "$place/new"
mv "$place"/new/skald-hub-* "$place/new/$name"
new="$place/new/$name"
sh "$new/install.sh"
cp -r "$programs" "$place/old"
for file in skald-hub skald-hub-app; do
    printf 'the next version' >>"$new/$file"
done
tar czf "$place/out/$name.tar.gz" -C "$place/new" "$name"
python3 "$root/scripts/update_server.py" "$place/out/$name.tar.gz" 8377 &
server=$!
same() {
    cmp "$programs/skald-hub" "$1/skald-hub"
    cmp "$programs/skald-hub-app" "$1/skald-hub-app"
}
tries=0
until "$hub" update --check | grep '"newest": "9.0.0"'; do
    tries=$((tries + 1))
    test "$tries" -lt 20
    sleep 1
done
touch "$place/out/spoil"
if "$hub" update; then
    echo "a wrong checksum did not stop the update"
    exit 1
fi
same "$place/old"
rm "$place/out/spoil"
"$hub" update
same "$new"
"$hub" settings
echo "the Hub updates itself, and a wrong checksum changes nothing"
