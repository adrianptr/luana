#!/bin/sh
# End-to-end check of the broker inside the Luana image (D-083), for development images only.
#
# It installs a signed .pak, starts a process in the scope the app host will give the app
# (luana-app-<id>.scope), another in the host's service, and a third outside both, and checks
# that the broker identifies each one from the kernel and answers as docs/permissions.md
# says. Every line it prints starts with PASS or FAIL; the exit status is 1 on any FAIL.
set -u

ctl=/usr/libexec/luana/luana-devctl
state=/var/lib/luana
socket=/run/luana/broker.sock
app=org.luana.demo
work=$(mktemp -d)
failures=0

check() {
    description=$1
    shift
    if "$@"; then
        echo "PASS: $description"
    else
        echo "FAIL: $description"
        failures=$((failures + 1))
    fi
}

# systemd removes a finished transient unit a moment later; starting a unit with the same
# name before that fails, and the identity the broker reads from the cgroup is the name. So
# wait until the name is free (up to 10 seconds).
wait_unit_gone() {
    tries=0
    while [ "$(systemctl show --property=LoadState --value "$1")" != "not-found" ]; do
        tries=$((tries + 1))
        [ "$tries" -lt 100 ] || return 1
        sleep 0.1
    done
}

# Runs luana-devctl in the scope of the app (stands in for an app process).
as_app() {
    wait_unit_gone "luana-app-$app.scope"
    systemd-run --quiet --scope --slice=luana.slice --unit="luana-app-$app" \
        "$ctl" call "$socket" "$@"
}

# Runs luana-devctl in the service of the host (stands in for the app host).
as_host() {
    wait_unit_gone luana-host.service
    systemd-run --quiet --wait --pipe --slice=luana.slice --unit=luana-host \
        "$ctl" call "$socket" "$@"
}

answer_has() {
    case $1 in *"$2"*) return 0 ;; *) return 1 ;; esac
}

"$ctl" make-pak "$work/demo.pak" "$app" 1.0.0 9 || exit 1
check "a signed package installs at the medium level" \
    "$ctl" install "$state" "$work/demo.pak" medium

reply=$(as_app permissions.query '{"permission":"notifications"}')
check "an app in its scope is identified and has not declared the permission: $reply" \
    answer_has "$reply" '"state":"undeclared"'

reply=$("$ctl" call "$socket" permissions.query '{"permission":"notifications"}')
check "a process outside the scopes is a stranger: $reply" \
    answer_has "$reply" '"Unauthorized"'

reply=$(as_host permissions.query "{\"app\":\"$app\",\"permission\":\"notifications\"}")
check "the host may name the app: $reply" answer_has "$reply" '"state":"undeclared"'

reply=$(as_app permissions.query "{\"app\":\"org.luana.other\",\"permission\":\"notifications\"}")
# The other app is not installed: if the broker believed the name it would answer UnknownApp
check "an app naming another app is still itself: $reply" \
    answer_has "$reply" '"state":"undeclared"'

reply=$(as_app operations.request '{"operation":"set-security-level","args":{"level":"low"}}')
check "an app cannot change the security level: $reply" \
    answer_has "$reply" '"error"'

check "the refused operation is in the audit log" \
    grep -q 'set-security-level' "$state/audit.log"

rm -rf "$work"
echo "TOTAL: $failures failed"
[ "$failures" -eq 0 ]
