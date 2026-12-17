#!/bin/bash
# All inputs are positional parameters. No user text is evaluated as shell code.
set -euo pipefail
bin="$(dirname "$0")/restic-linux"
mode=$1
src=$2
repo=$3
key=$4
dest=$5
shift 5
export RESTIC_REPOSITORY="$repo" RESTIC_PASSWORD_FILE="$key"
if [[ $mode == restore ]]; then
    dest=$(realpath -m -- "$dest")
    origin=$(realpath -m -- "$src")
    case "$dest/" in /mnt/*|/proc/*|/dev/*|/run/*|/sys/*|"$origin/"*) echo 'Choose a separate Linux folder.' >&2; exit 8;; esac
    mkdir -p -- "$(dirname -- "$dest")"
    mkdir -- "$dest"
    exec "$bin" "$@" --target "$dest" --verify --overwrite never
fi
if [[ $mode != wsl && $mode != compose ]]; then exec "$bin" "$@"; fi
cd -P -- "$src"
case "$PWD/" in /mnt/*|/proc/*|/dev/*|/run/*|/sys/*|//) echo 'Choose an ordinary Linux folder.' >&2; exit 8;; esac
if [[ $mode == compose ]]; then
    [[ -f docker-compose.yml || -f docker-compose.yaml || -f compose.yaml || -f compose.yml ]] || { echo 'Missing Compose file' >&2; exit 5; }
    running=$(docker compose ps --status running -q)
    ids=()
    if [[ -n "$running" ]]; then
        mapfile -t ids <<< "$running"
        for id in "${ids[@]}"; do [[ $id =~ ^[0-9a-f]{12,64}$ ]] || exit 5; done
        restart() {
            trap - EXIT
            docker start "${ids[@]}" >/dev/null || { echo 'Could not restart containers. Check docker ps -a.' >&2; exit 9; }
        }
        trap restart EXIT
        trap 'exit 130' INT TERM HUP
        docker stop -t 60 "${ids[@]}" >/dev/null
    fi
fi
"$bin" "$@" .
