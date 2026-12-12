#!/bin/sh
# Runs the tests of the Luana components inside the development image, in QEMU (D-083).
#
# Usage: tools/test-image.sh [--timeout=SECONDS]
#
# Build the image first (tools/build.sh image). The script boots it without a window on a
# fresh disk, waits for the login, runs the ptests of the broker crates, the end-to-end
# check of the broker, the graphics check (kmscube), the compositor checks and the web engine
# check through the serial console, prints every PASS/FAIL line and powers the system off.
# Exit status: 0 if everything passed, 1 if a test failed, 2 if the system did not boot or
# answer in time. The development image only: the tests are not in the images to be
# distributed.
set -eu

cd "$(dirname "$0")/.."

timeout=300
for arg in "$@"; do
    case "$arg" in
        --timeout=*) timeout="${arg#--timeout=}" ;;
        -h | --help)
            sed -n '2,12s/^# \{0,1\}//p' "$0"
            exit 0
            ;;
        *)
            echo "test-image.sh: unknown option $arg" >&2
            exit 2
            ;;
    esac
done

work=$(mktemp -d)
console_in="$work/in"
console_log="$work/console.log"
mkfifo "$console_in"
: >"$console_log"
qemu_pid=""

cleanup() {
    [ -z "$qemu_pid" ] || kill "$qemu_pid" 2>/dev/null || true
    pkill -f "tail -f $console_in" 2>/dev/null || true
    rm -rf "$work"
}
trap cleanup EXIT INT TERM

# Waits until the console log has the text, or the time is over.
wait_for() {
    text=$1
    seconds=$2
    while [ "$seconds" -gt 0 ]; do
        grep -qF "$text" "$console_log" && return 0
        sleep 1
        seconds=$((seconds - 1))
    done
    return 1
}

# Sends a command to the console, then waits for its end marker. The marker is computed by
# the shell of the image, so the echo of the command itself never contains it.
run_in_image() {
    : >"$console_log"
    # The arithmetic must be expanded by the shell of the image, not by this one
    # shellcheck disable=SC2016
    printf '%s; echo "END-$((40 + 2))"\n' "$1" >"$console_in"
    wait_for "END-42" "$timeout" || {
        echo "test-image.sh: no answer in $timeout seconds: $1" >&2
        exit 2
    }
    tr -d '\r' <"$console_log" | grep -E '^(PASS|FAIL|TOTAL)' || true
}

# The pipe stays open as long as tail runs, so QEMU does not see the end of its input.
(tail -f "$console_in" | tools/run-qemu.sh --reset --text >>"$console_log" 2>&1) &
qemu_pid=$!

echo "Booting the image in QEMU..."
wait_for "luana:~#" "$timeout" || {
    echo "test-image.sh: the system did not reach the login shell" >&2
    exit 2
}

results="$work/results"
{
    run_in_image "ptest-runner luana-broker"
    run_in_image "/usr/libexec/luana/luana-e2e-broker"
    # Graphics stack (Phase 2): GBM, EGL and OpenGL ES on the DRM device, drawn on the CPU
    # by llvmpipe in QEMU
    run_in_image 'if kmscube -c 30 >/tmp/kmscube.log 2>&1; then echo "PASS: kmscube draws through EGL and OpenGL ES"; else echo "FAIL: kmscube"; fi'
    # shellcheck disable=SC2016
    # Compositor: the display is opened through DRM, drawn on the CPU and a frame is shown
    run_in_image 'if /usr/libexec/luana/luana-compositor --socket /run/luana/wayland-test --exit-after-first-frame >/tmp/compositor.log 2>&1; then echo "PASS: the compositor shows a frame on the display"; else echo "FAIL: compositor: $(tail -n 1 /tmp/compositor.log)"; fi'
    # shellcheck disable=SC2016
    # Windows: an app opens a window and the compositor draws it on the display
    run_in_image 'sock=/run/luana/wayland-test2; rm -f $sock; /usr/libexec/luana/luana-compositor --socket $sock --exit-after-window-drawn >/tmp/window.log 2>&1 & comp=$!; sleep 1; /usr/libexec/luana/luana-test-window $sock >/tmp/test-window.log 2>&1 & if wait $comp; then echo "PASS: the compositor draws the window of an app"; else echo "FAIL: window: $(tail -n 4 /tmp/window.log | tr "\n" " "); client: $(tail -n 2 /tmp/test-window.log | tr "\n" " ")"; fi'
    # shellcheck disable=SC2016
    # Web engine: the library is installed and every library it needs is found
    run_in_image 'lib=$(ls /usr/lib/libWPEWebKit-2.0.so.* 2>/dev/null | head -n 1); if [ -n "$lib" ] && ! ldd "$lib" | grep -q "not found"; then echo "PASS: WPE WebKit is installed and its libraries resolve"; else echo "FAIL: WPE WebKit libraries"; fi'
} | tee "$results"

printf 'poweroff\n' >"$console_in"
sleep 5

if grep -q '^FAIL' "$results" || ! grep -q '^PASS' "$results"; then
    echo "Result: FAILED"
    exit 1
fi
echo "Result: all passed"
