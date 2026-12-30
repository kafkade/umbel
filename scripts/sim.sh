#!/usr/bin/env bash
# Shared by test-app.sh and test-ui.sh: the id of umbel's own simulator, "umbel UI",
# created on first use and booted. Never the simulator other kafkade apps' UI tests use.
set -euo pipefail

name="umbel UI"
device_type="com.apple.CoreSimulator.SimDeviceType.iPhone-17-Pro"

udid=$(xcrun simctl list devices available -j |
  python3 -c "import json,sys; d=json.load(sys.stdin)['devices']; print(next((x['udid'] for r in d.values() for x in r if x['name']=='$name'), ''))")
if [[ -z "$udid" ]]; then
  runtime=$(xcrun simctl list runtimes -j |
    python3 -c "import json,sys; r=[x for x in json.load(sys.stdin)['runtimes'] if x['platform']=='iOS' and x['isAvailable'] and x['version'].startswith('26')]; print(r[-1]['identifier'] if r else '')")
  [[ -n "$runtime" ]] || { echo "sim.sh: no iOS 26 runtime installed" >&2; exit 1; }
  udid=$(xcrun simctl create "$name" "$device_type" "$runtime")
fi
# Boot it and wait until it's ready: a simulator still finishing its first boot refuses to
# launch the test runner ("Application failed preflight checks").
xcrun simctl bootstatus "$udid" -b >/dev/null
echo "$udid"
