#!/usr/bin/env bash
# The alpha uses no network (spec FR-033, V1-9): builds the app as it ships (Release, for the
# simulator, unsigned) and fails if any of its binaries links a networking framework or
# imports a networking API, or if its Info.plist asks for network, ATS or location access.
# Pass a built umbel.app to check that one instead. The device run at 100% loss stays with
# T083; this makes the code review repeatable.
set -euo pipefail
cd "$(dirname "$0")/.."

app=${1:-}
if [[ -z "$app" ]]; then
  [[ -f apple/umbel/Resources/care-library.db ]] || bash scripts/build-library.sh
  xcodegen --quiet --spec apple/project.yml
  # arm64 only: UmbelFFI.xcframework has no x86_64 simulator slice.
  xcodebuild build -project apple/umbel.xcodeproj -scheme umbel -configuration Release \
    -destination 'generic/platform=iOS Simulator' -derivedDataPath target/no-network \
    ARCHS=arm64 CODE_SIGNING_ALLOWED=NO -quiet 2>&1 | { grep -E 'error:' || true; }
  app=target/no-network/Build/Products/Release-iphonesimulator/umbel.app
fi
[[ -d "$app" ]] || { echo "check-no-network.sh: no app at $app" >&2; exit 1; }

# Frameworks that open connections, or exist to.
frameworks='/(Network|CFNetwork|WebKit|NetworkExtension|MultipeerConnectivity|CloudKit|SystemConfiguration)\.framework/|/libnetwork\.dylib'
# APIs that open connections. File URLs and SwiftUI's Link (which hands off to Safari) aren't
# among them.
apis='URLSession|NSURLConnection|NSURLDownload|NSStream|WKWebView|NWConnection|NWListener|NWBrowser|NWPathMonitor|CFSocket|CFStreamCreatePairWithSocket|SCNetworkReachability|^_nw_|^_(socket|connect|getaddrinfo|gethostbyname2?|sendto|recvfrom)$'
# Info.plist keys for network, ATS exceptions or location.
keys='NSAppTransportSecurity|NSLocalNetworkUsageDescription|NSBonjourServices|NSLocation'

failed=0
checked=0
while IFS= read -r -d '' file; do
  otool -h "$file" >/dev/null 2>&1 || continue
  file -b "$file" | grep -q 'Mach-O' || continue
  checked=$((checked + 1))
  name=${file#"$app"/}
  if linked=$(otool -L "$file" | tail -n +2 | grep -E "$frameworks"); then
    echo "check-no-network.sh: $name links a networking framework:" >&2
    echo "$linked" >&2
    failed=1
  fi
  if used=$(nm -u "$file" 2>/dev/null | grep -E "$apis"); then
    echo "check-no-network.sh: $name imports networking APIs:" >&2
    echo "$used" >&2
    failed=1
  fi
done < <(find "$app" -type f -print0)
(( checked > 0 )) || { echo "check-no-network.sh: no binaries in $app" >&2; exit 1; }

if found=$(plutil -p "$app/Info.plist" | grep -E "\"($keys)"); then
  echo "check-no-network.sh: Info.plist asks for network or location access:" >&2
  echo "$found" >&2
  failed=1
fi
# Network entitlements (the Mac app's sandbox) and push.
if found=$(grep -rlE 'com\.apple\.security\.network|aps-environment' apple/project.yml apple/umbel 2>/dev/null); then
  echo "check-no-network.sh: network or push entitlements in:" >&2
  echo "$found" >&2
  failed=1
fi

(( failed == 0 )) || exit 1
echo "check-no-network.sh: passed: no networking in the app's binaries ($checked), Info.plist or entitlements"
