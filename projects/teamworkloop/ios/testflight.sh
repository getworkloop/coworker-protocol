#!/bin/bash
# Run from a signed-in Xcode account, or pass the team API key in CI.
set -euo pipefail
cd "$(dirname "$0")"
case "${1:-}" in
  ""|--check) ;;
  *) echo "Usage: $0 [--check]" >&2; exit 2 ;;
esac
config="$HOME/.config/teamworkloop/testflight"
if [[ -z "${KEY:-}" && -z "${KEY_ID:-}" && -f "$config/key-id" ]]; then
  KEY_ID=$(<"$config/key-id")
  ISSUER=$(<"$config/issuer")
  TEAM=${TEAM:-$(<"$config/team")}
  KEY=$(<"$config/AuthKey_$KEY_ID.p8")
fi
: "${TEAM:?Set TEAM to the Apple developer team ID}"
manage=NO
if [[ -z "${BUILD_NUMBER:-}" ]]; then
  manage=YES
  BUILD_NUMBER=1
fi
[[ "$BUILD_NUMBER" =~ ^[1-9][0-9]*$ ]] || exit 2
umask 077
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
auth=(-allowProvisioningUpdates)
if [[ -n "${KEY:-}" ]]; then
  : "${KEY_ID:?}" "${ISSUER:?}"
  keyfile="$work/AuthKey_$KEY_ID.p8"
  printf '%s\n' "$KEY" > "$keyfile"
  unset KEY
  auth+=(-authenticationKeyPath "$keyfile" -authenticationKeyID "$KEY_ID" -authenticationKeyIssuerID "$ISSUER")
fi
if [[ "${1:-}" == --check ]]; then
  : "${keyfile:?Configure the TestFlight API key first}"
  cd "$work"
  export CHECK_BUILD=${BUILD_NUMBER_TO_CHECK:-4}
  API_PRIVATE_KEYS_DIR="$work" xcrun altool --generate-jwt \
    --api-key "$KEY_ID" --api-issuer "$ISSUER" 2>&1 | python3 -c '
import json, os, re, sys, urllib.request, urllib.parse
token = re.search(r"eyJ[\w-]+\.[\w-]+\.[\w-]+", sys.stdin.read())
if not token:
    sys.exit("Apple could not generate a TestFlight API token")
number = os.environ["CHECK_BUILD"]
url = "https://api.appstoreconnect.apple.com/v1/builds?" + urllib.parse.urlencode({
    "filter[app]": "6849660325", "filter[version]": number, "filter[preReleaseVersion.version]": "0.1"
})
request = urllib.request.Request(url, headers={"Authorization": "Bearer " + token.group()})
with urllib.request.urlopen(request, timeout=30) as response:
    builds = json.load(response)["data"]
if len(builds) != 1:
    sys.exit(f"Expected a single TeamWorkloop 0.1 ({number}) build")
print(f"TeamWorkloop 0.1 ({number}):", builds[0]["attributes"]["processingState"])
'
  exit
fi
archive="$PWD/target/TeamWorkloop-$BUILD_NUMBER.xcarchive"
if [[ $manage == YES ]]; then
  archive="$PWD/target/TeamWorkloop-auto-$(date -u +%Y%m%d%H%M%S).xcarchive"
fi
xcodegen generate
xcodebuild archive -scheme TeamWorkloop -configuration Release \
  -destination 'generic/platform=iOS' -archivePath "$archive" \
  "PATH=$PATH" "CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}" \
  DEVELOPMENT_TEAM="$TEAM" CODE_SIGNING_ALLOWED=NO \
  CURRENT_PROJECT_VERSION="$BUILD_NUMBER"
options="$work/Export.plist"
plutil -create xml1 "$options"
plutil -insert teamID -string "$TEAM" "$options"
plutil -insert method -string app-store-connect "$options"
plutil -insert destination -string upload "$options"
plutil -insert signingStyle -string automatic "$options"
plutil -insert manageAppVersionAndBuildNumber -bool "$manage" "$options"
plutil -insert testFlightInternalTestingOnly -bool YES "$options"
# Sign at export with Apple Distribution. Use Apple's rsync for both sides
# of Xcode's local packaging step, even when Homebrew is first on PATH.
PATH=/usr/bin:/bin:/usr/sbin:/sbin xcodebuild -exportArchive -archivePath "$archive" \
  -exportPath "$work/export" -exportOptionsPlist "$options" "${auth[@]}"
