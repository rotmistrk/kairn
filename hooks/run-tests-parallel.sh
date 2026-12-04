#!/bin/bash
# Run every test binary of the workspace, several at a time.
#
# `cargo test` runs test binaries one after another (only the tests inside
# one binary run in parallel), and with 240+ integration test binaries most
# of the time is spent waiting. This builds them once, runs them
# KAIRN_TEST_JOBS at a time (default: the number of CPUs), then runs the
# doc tests. Each binary runs its own tests on KAIRN_TEST_THREADS threads
# (default 2), so JOBS x THREADS stays near the number of CPUs; more makes the
# machine thrash (load 50+ was seen with 8 binaries on 8 threads each).
# Output of every binary is kept, and all of it is printed to stdout at the
# end so the caller can apply its checks to the whole run.
#
# Exit code: 0 when every binary passed, 1 otherwise.
set -u

CPUS="$(sysctl -n hw.ncpu 2>/dev/null || nproc 2>/dev/null || echo 4)"
THREADS="${KAIRN_TEST_THREADS:-2}"
JOBS="${KAIRN_TEST_JOBS:-$(( CPUS / THREADS > 1 ? CPUS / THREADS : 1 ))}"
OUT_DIR="$(mktemp -d "${TMPDIR:-/tmp}/kairn-tests.XXXXXX")"
trap 'rm -rf "$OUT_DIR"' EXIT

# 1. Build all test binaries; list the executables cargo produced.
if ! cargo test --workspace --no-run --message-format=json > "$OUT_DIR/build.json" 2> "$OUT_DIR/build.err"; then
    cat "$OUT_DIR/build.err"
    exit 1
fi
grep '"reason":"compiler-artifact"' "$OUT_DIR/build.json" \
    | grep '"profile":{[^}]*"test":true' \
    | grep -o '"executable":"[^"]*"' \
    | sed 's/"executable":"\(.*\)"/\1/' \
    | sort -u > "$OUT_DIR/binaries.txt"
if [ ! -s "$OUT_DIR/binaries.txt" ]; then
    echo "No test binaries were built"
    exit 1
fi

# 2. Run them, JOBS at a time, from the package root (as cargo does).
run_one() {
    local bin="$1" out_dir="$2" threads="$3"
    local name
    name="$(basename "$bin")"
    "$bin" --test-threads="$threads" > "$out_dir/$name.log" 2>&1
    echo $? > "$out_dir/$name.status"
}
export -f run_one
xargs -P "$JOBS" -I{} bash -c 'run_one "$@"' _ {} "$OUT_DIR" "$THREADS" < "$OUT_DIR/binaries.txt"

# 3. Doc tests (not in the binaries above).
cargo test --workspace --doc > "$OUT_DIR/doctests.log" 2>&1
echo $? > "$OUT_DIR/doctests.status"

# 4. Report: every log, then the overall result.
FAILED=0
for status in "$OUT_DIR"/*.status; do
    log="${status%.status}.log"
    cat "$log"
    if [ "$(cat "$status")" != "0" ]; then
        FAILED=1
        echo "test binary failed: $(basename "${status%.status}") (exit $(cat "$status"))"
    fi
done
echo "ran $(wc -l < "$OUT_DIR/binaries.txt" | tr -d ' ') test binaries, $JOBS at a time, $THREADS threads each"
exit $FAILED
