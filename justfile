# https://just.systems

alias b := build
alias it := integration-tests

build:
    prek run
    cargo build

check:
    prek run --all-files --hook-stage manual

test:
    cargo test

# Run the CLI on every CSV in test-files/, writing <name>-result.csv (stdout)
# and <name>-errors.txt (stderr, removed if empty) next to each
integration-tests:
    #!/usr/bin/env bash
    set -euo pipefail
    # Build first so compiler warnings stay in the terminal, not the errors file
    cargo build -q -p trx-cli
    bin="${CARGO_TARGET_DIR:-target}/debug/trx-cli"
    for f in test-files/*.csv; do
        [[ "$f" == *-result.csv ]] && continue
        out="${f%.csv}-result.csv"
        err="${f%.csv}-errors.txt"
        status=0
        "$bin" "$f" > "$out" 2> "$err" || status=$?
        if [[ -s "$err" ]]; then
            echo "$f -> $out, $err (exit $status)"
        else
            rm -f "$err"
            echo "$f -> $out (exit $status)"
        fi
    done
