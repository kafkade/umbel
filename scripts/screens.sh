#!/usr/bin/env bash
# Copies the screenshots ScreensUITests keeps (light, dark, largest text) into
# docs/design/screens/ as WebP. Run after the UI tests with a result bundle:
#   bash scripts/test-ui.sh -only-testing:umbelUITests/ScreensUITests -resultBundlePath /tmp/screens.xcresult
#   bash scripts/screens.sh /tmp/screens.xcresult
set -euo pipefail
cd "$(dirname "$0")/.."

bundle=${1:?usage: scripts/screens.sh path/to/result.xcresult}
out=docs/design/screens
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

xcrun xcresulttool export attachments --path "$bundle" --output-path "$work" >/dev/null
mkdir -p "$out"
python3 - "$work" "$out" <<'PY'
import json, subprocess, sys
work, out = sys.argv[1], sys.argv[2]
for test in json.load(open(f"{work}/manifest.json")):
    for a in test["attachments"]:
        name = a.get("suggestedHumanReadableName", "")
        if not name.startswith("screen-"):
            continue
        target = f"{out}/{name.split('_0_')[0].removeprefix('screen-')}.webp"
        subprocess.run(["cwebp", "-quiet", "-q", "80", "-resize", "603", "0",
                        f"{work}/{a['exportedFileName']}", "-o", target], check=True)
        print(target)
PY
