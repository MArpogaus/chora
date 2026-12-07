#!/bin/sh
# The command of a window manager pane of the demo (the setting
# `managers` of the construct in demo/scene-cube.sh): it reads the
# environment that demo/services.py wrote for the look (its config, data
# and home folders, the seeded morning of mc, the stub clock), then runs
# the look with the `--output` that the construct gives it.
#
# Usage: demo/manager.sh CONFIG LOOK COMMAND [ARGS...]
set -eu
config=$1
look=$2
shift 2
if [ -f "$config/$look.env" ]; then
    set -a
    # shellcheck source=/dev/null
    . "$config/$look.env"
    set +a
fi
exec "$@"
