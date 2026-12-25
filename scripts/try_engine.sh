#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
SKALD_HUB_HOME=$(mktemp -d)
export SKALD_HUB_HOME
hub="$root/target/release/skald-hub"
set -x
"$hub" list
"$hub" install 0.2.1
"$hub" kinds | tail -20
"$hub" new first --kind platformer2d
"$hub" new second --kind empty
"$hub" projects
"$hub" doctor
"$hub" install 0.2.0
"$hub" use first 0.2.0
"$hub" remove 0.2.1
"$hub" open first || true
