#!/usr/bin/env bash
# The mutation gate's judge: run cherenkov over a tree and judge each tier's
# kill rate from its JSON events.
#
#   cherenkov-judge.sh <tree> <out-dir> "<prefix=percent ...>" <patch|-> [glob...]
#
# <tree> is a throwaway checkout (the staged tree, or a commit's). <patch> is a
# unified diff of what to mutate (`--in-diff`), or `-` for every mutant of the
# globs (default: every Rust source under crates/). <out-dir> gets events.jsonl
# (cherenkov's stdout), run.err, verdicts.jsonl, deficiencies.jsonl, missed.txt
# and, on a failure, verdict.txt.
#
# Judgement. A mutant is killed when cherenkov's verdict is `killed` or
# `timeout`, and missed when it is `survived`, `not-called` or `not-reached`
# (no test calls its code, which no test could kill either). `unviable`
# (rustc refuses the mutant) and `unsupported` (cherenkov cannot run that kind
# of mutant yet) count neither way; the unsupported ones are counted in the
# report and written to deficiencies.jsonl. `unevaluable` and
# `evaluator-raised` (cherenkov could not judge) are reported and not counted.
#
# Two checks guard the tool, not the code: every planned mutant of an
# `--in-diff` run must lie inside the diff (or in a package whose tests the diff
# changes: cherenkov then plans every function of that package, judged by the
# changed tests), and the run must finish complete. A mutant outside the diff
# fails the gate and is named: it is a cherenkov defect, and its verdict would
# say nothing about the change.
#
# cherenkov picks Go for a directory with a go.mod, whatever else is in it, so
# the Go module's files are removed from the (throwaway) tree first.
set -euo pipefail

tree=$1 out=$2 tiers=$3 patch=$4
shift 4
globs=("$@")
[ "${#globs[@]}" -gt 0 ] || globs=('crates/**/*.rs')

verdict() { printf '%s\n' "$@" | tee -a "$out/verdict.txt"; }

if ! command -v cherenkov >/dev/null 2>&1; then
    echo "FAIL mutants: cherenkov is not installed; the mutation gate cannot pass by not running." >&2
    echo "Install it: cargo install --path crates/root/bin/cherenkov (in the cherenkov checkout)" >&2
    exit 1
fi
gdb_major=$(gdb --version 2>/dev/null | sed -n '1s/.* \([0-9][0-9]*\)\.[0-9.]*$/\1/p')
if [ "${gdb_major:-0}" -lt 14 ]; then
    echo "FAIL mutants: cherenkov needs gdb 14 or later (found: ${gdb_major:-none})." >&2
    exit 1
fi

rm -rf "$out"
mkdir -p "$out"
rm -f "$tree/go.mod" "$tree/go.sum"

filter=()
for glob in "${globs[@]}"; do filter+=(-f "$glob"); done
diff_args=()
if [ "$patch" != "-" ]; then diff_args=(--in-diff "$patch"); fi

if [ "$patch" != "-" ]; then
    # The diff's files, and the packages whose tests it changes.
    mapfile -t diff_files < <(sed -n 's|^+++ b/||p' "$patch" | sort -u)
    test_dirs=()
    for file in "${diff_files[@]}"; do
        case "$file" in
            */src/*.test.rs) test_dirs+=("${file%%/src/*}") ;;
            */tests/*.rs) test_dirs+=("${file%%/tests/*}") ;;
        esac
    done
    # Added line ranges of each file, for the planned mutants' spans.
    planned=$(cherenkov plan "$tree" --names "${filter[@]}" "${diff_args[@]}" 2>"$out/plan.err") || {
        verdict "cherenkov could not plan the staged diff"
        tail -n 5 "$out/plan.err" | sed 's/^/  /'
        exit 1
    }
    outside=$(awk -F: 'NR==FNR { inside[$0] = 1; next } !($1 in inside) { print }' \
        <(printf '%s\n' "${diff_files[@]}") <(printf '%s\n' "$planned") | while IFS= read -r line; do
            file=${line%%:*}
            owned=0
            for dir in "${test_dirs[@]:-}"; do
                [ -n "$dir" ] && [[ $file == "$dir"/* ]] && owned=1
            done
            [ "$owned" -eq 1 ] || printf '%s\n' "$line"
        done)
    if [ -n "$outside" ]; then
        verdict "cherenkov planned mutants outside the staged diff (--in-diff over-reach, a cherenkov defect): $(grep -c . <<< "$outside")"
        head -n 10 <<< "$outside" | sed 's/^/  /'
        exit 1
    fi
    if [ -z "$planned" ]; then
        echo "mutants: no mutants: the staged diff changes no mutable code."
        exit 0
    fi
fi

# The run is in a session of its own, so what it leaves behind (a test's
# process the mutant kept from stopping) is killed when it ends or the gate is
# interrupted, and named.
work=$(mktemp -d)
session="$work/session"
reap() {
    local sid left
    sid=$(cat "$session" 2>/dev/null) || return 0
    [ -n "$sid" ] || return 0
    left=$(ps -o pid=,args= -s "$sid" 2>/dev/null) || true
    if [ -n "$left" ]; then
        echo "mutants: killed what the run left running:"
        sed 's/^ */  /' <<< "$left"
        pkill -KILL -s "$sid" || true
    fi
}
# cherenkov's viability check leaves copies of the whole tree (Go files too)
# under the target directory, where `go vet ./...` would read them.
trap 'reap; rm -rf "$work" "${CARGO_TARGET_DIR:-$tree/target}/cherenkov-viability"' EXIT
trap 'exit 130' INT TERM HUP

rc=0
setsid --wait bash -c 'echo $$ > "$1"; shift; exec "$@"' mutants-session "$session" \
    cherenkov run "$tree" --format json --ephemeral --jobs "${CHERENKOV_JOBS:-3}" \
        "${filter[@]}" "${diff_args[@]}" \
        --verdicts "$out/verdicts.jsonl" --deficiency-log "$out/deficiencies.jsonl" \
        > "$out/events.jsonl" 2> "$out/run.err" 9>&- &
pid=$!
# A run that writes nothing for 25 minutes is hung: stop it.
while kill -0 "$pid" 2>/dev/null; do
    sleep 5
    last=$(stat -c %Y "$out/events.jsonl" "$out/run.err" | sort -n | tail -n 1)
    if [ $(($(date +%s) - last)) -gt 1500 ]; then
        verdict "cherenkov wrote nothing for 25 minutes and was stopped"
        kill "$pid" 2>/dev/null || true
        break
    fi
done
wait "$pid" || rc=$?
reap

status=$(jq -r 'select(.event == "run.finished") | .status' "$out/events.jsonl" 2>/dev/null | tail -n 1)
if [ "$status" != "complete" ]; then
    verdict "cherenkov did not finish the run (status: ${status:-none}, exit $rc)"
    tail -n 8 "$out/run.err" | sed 's/^/  /'
    exit 1
fi

decided=$(jq -c 'select(.event == "mutant.decided")' "$out/events.jsonl")
if [ -z "$decided" ]; then
    echo "mutants: no mutants: nothing in the run was judged."
    exit 0
fi

if [ "$patch" != "-" ]; then
    # The decided mutants as well as the planned ones.
    outside=$(jq -r '.file' <<< "$decided" | sort -u | while IFS= read -r file; do
        printf '%s\n' "${diff_files[@]}" | grep -qxF "$file" && continue
        owned=0
        for dir in "${test_dirs[@]:-}"; do
            [ -n "$dir" ] && [[ $file == "$dir"/* ]] && owned=1
        done
        [ "$owned" -eq 1 ] || printf '%s\n' "$file"
    done)
    if [ -n "$outside" ]; then
        verdict "cherenkov judged mutants outside the staged diff (--in-diff over-reach, a cherenkov defect):"
        sed 's/^/  /' <<< "$outside"
        exit 1
    fi
fi

# The surviving mutants, by cargo-mutants' spelling of their names.
jq -r 'select(.verdict == "survived" or .verdict == "not-called" or .verdict == "not-reached")
    | "\(.file):\(.line):\(.column): replace \(.original | gsub("\n"; " ") | .[0:40]) with \(.mutated | gsub("\n"; " ") | .[0:40]) in \(.function) [\(.verdict)]"' \
    <<< "$decided" > "$out/missed.txt"

report=$(jq -rs --arg tiers "$tiers" '
    ($tiers | split(" ") | map(split("=") | {prefix: .[0], min: (.[1] | tonumber)})) as $t
    | map(select(.event == "mutant.decided")
        | . as $m | . + {tier: ([$t[] | . as $tier | select($m.file | startswith($tier.prefix + "/"))] | max_by(.prefix | length))})
    | if any(.[]; .tier == null) then "UNTIERED \(map(select(.tier == null) | .file) | unique | join(" "))"
      else group_by(.tier.prefix)[]
        | (map(select(.verdict == "killed" or .verdict == "timeout")) | length) as $killed
        | (map(select(.verdict == "survived" or .verdict == "not-called" or .verdict == "not-reached")) | length) as $missed
        | ($killed + $missed) as $viable | .[0].tier as $tier
        | (if $viable == 0 then 100 else ($killed * 100 / $viable | floor) end) as $rate
        | "\(if $killed * 100 >= $tier.min * $viable then "pass" else "FAIL" end)  \($tier.prefix): \($killed)/\($viable) killed (\($rate)%), threshold \($tier.min)%"
            + (map(select(.verdict == "unviable")) | length | if . > 0 then "; \(.) unviable, not counted" else "" end)
            + (map(select(.verdict == "unsupported")) | length | if . > 0 then "; \(.) unsupported, not counted" else "" end)
            + (map(select(.verdict == "unevaluable" or .verdict == "evaluator-raised")) | length | if . > 0 then "; \(.) unjudged, not counted" else "" end)
            + (map(select(.verdict == "timeout")) | length | if . > 0 then "; \(.) timed out, counted killed" else "" end)
      end' <<< "$decided")

if grep -q '^UNTIERED' <<< "$report"; then
    verdict "no threshold in mutation_thresholds (rust.justfile) for: ${report#UNTIERED }"
    exit 1
fi
echo "mutants: kill rate by tier:"
sed 's/^/  /' <<< "$report"
unsupported=$(wc -l < "$out/deficiencies.jsonl" 2>/dev/null || echo 0)
echo "mutants: $unsupported mutants cherenkov could not run (unsupported), in $out/deficiencies.jsonl"
if grep -q '^FAIL' <<< "$report"; then
    verdict "below the kill-rate threshold: $(grep '^FAIL' <<< "$report" | sed 's/^FAIL  //; s/;.*//' | paste -sd ';' | sed 's/;/; /g')" \
        "kill rate by tier:" "$(sed 's/^/  /' <<< "$report")"
    exit 1
fi
