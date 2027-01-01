#!/usr/bin/env bash

set -uo pipefail

repository_directory="${CLAUDE_PROJECT_DIR:-$PWD}"
cd "$repository_directory" 2>/dev/null || exit 0
[[ -f .kanbus.yml ]] || exit 0

kanbus_command="$(command -v kbs || command -v kanbus)" || exit 0
work_in_progress_json="$("$kanbus_command" now --raw --json --list 2>/dev/null)" || exit 0
[[ -z "${work_in_progress_json//[[:space:]]/}" || "$work_in_progress_json" == "[]" ]] && exit 0

printf 'Kanbus work in progress on this repository board:\n%s\n' "$work_in_progress_json"
