#!/usr/bin/env bash
set -euo pipefail

unset CDPATH
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

if ! command -v "${COMPARATOR_BWRAP:-bwrap}" >/dev/null; then
    echo 'Kernel replay requires Linux and bubblewrap (bwrap).' >&2
    exit 1
fi

cargo build --locked --release -p horizon-cli
target_dir=$(cargo metadata --format-version 1 --no-deps --locked | jq -r .target_directory)
cli="$target_dir/release/horizon-cli"

cd formal
export LEAN_NUM_THREADS="${LEAN_NUM_THREADS:-2}"
lake build --wfail
lake env leanchecker --verbose Horizon

# Keep audit failures visible, including compiler diagnostics written to stdout.
audit=$(lake env lean -DwarningAsError=true --run Audit.lean) || {
    status=$?
    printf '%s\n' "$audit" >&2
    exit "$status"
}
# Split across lines as well as spaces, without shell expansion of theorem names.
IFS=' ' read -r -a names <<< "${audit//[[:space:]]/ }"
if (( ${#names[@]} == 0 )); then
    echo 'Audit.lean returned no theorem names.' >&2
    exit 1
fi

export_file=$(mktemp "${TMPDIR:-/tmp}/horizon-export.XXXXXXXX")
trap 'rm -f -- "$export_file"' EXIT
lake env leanexport Horizon -- "${names[@]}" >"$export_file"
lake check --from-export "$export_file"

lake env lean -DwarningAsError=true --run Verify.lean "$cli"
