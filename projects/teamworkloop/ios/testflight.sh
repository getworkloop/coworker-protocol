#!/bin/bash
# Run from a signed-in Xcode account, or pass the team API key in CI.
set -euo pipefail
cd "$(dirname "$0")"
case "${1:-}" in
  ""|--check|--next) ;;
  *) echo "Usage: $0 [--check|--next]" >&2; exit 2 ;;
esac
destination=upload
config="$HOME/.config/teamworkloop/testflight"
if [[ -z "${KEY:-}" && -z "${KEY_ID:-}" && -f "$config/key-id" ]]; then
  destination=export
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
  if [[ $destination == upload ]]; then
    auth+=(-authenticationKeyPath "$keyfile" -authenticationKeyID "$KEY_ID" -authenticationKeyIssuerID "$ISSUER")
  fi
fi
build_info() (
  : "${keyfile:?Configure the TestFlight API key first}"
  cd "$work"
  export CHECK_BUILD="$1"
  API_PRIVATE_KEYS_DIR="$work" xcrun altool --generate-jwt \
    --api-key "$KEY_ID" --api-issuer "$ISSUER" 2>&1 | python3 -c '
import json, os, re, sys, urllib.request, urllib.parse
token = re.search(r"eyJ[\w-]+\.[\w-]+\.[\w-]+", sys.stdin.read())
if not token:
    sys.exit("Apple could not generate a TestFlight API token")
number = os.environ["CHECK_BUILD"]
if number == "next":
    url = "https://api.appstoreconnect.apple.com/v1/apps/6849660325/buildUploads?limit=200"
else:
    url = "https://api.appstoreconnect.apple.com/v1/builds?" + urllib.parse.urlencode({
        "filter[app]": "6849660325", "filter[preReleaseVersion.version]": "0.1", "filter[version]": number
    })
request = urllib.request.Request(url, headers={"Authorization": "Bearer " + token.group()})
with urllib.request.urlopen(request, timeout=30) as response:
    page = json.load(response)
builds = page["data"]
if number == "next":
    versions = [item["attributes"]["cfBundleVersion"] for item in builds
                if item["attributes"]["platform"] == "IOS"
                and item["attributes"]["cfBundleShortVersionString"] == "0.1"]
    if page["links"].get("next") or not versions:
        sys.exit("Cannot infer next version. Specify BUILD_NUMBER.")
    print(1 + max(map(int, versions)))
    sys.exit(0)
if len(builds) != 1:
    sys.exit(f"Expected a single TeamWorkloop 0.1 ({number}) build")
print(f"TeamWorkloop 0.1 ({number}):", builds[0]["attributes"]["processingState"])
'
)
case "${1:-}" in
  --check) build_info "${BUILD_NUMBER_TO_CHECK:-4}"; exit ;;
  --next) build_info next; exit ;;
esac
if [[ $destination == export && $manage == YES ]]; then
  BUILD_NUMBER=$(build_info next)
  manage=NO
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
plutil -insert destination -string "$destination" "$options"
plutil -insert signingStyle -string automatic "$options"
plutil -insert manageAppVersionAndBuildNumber -bool "$manage" "$options"
plutil -insert testFlightInternalTestingOnly -bool YES "$options"
# Sign at export with Apple Distribution. Use Apple's rsync for both sides
# of Xcode's local packaging step, even when Homebrew is first on PATH.
PATH=/usr/bin:/bin:/usr/sbin:/sbin xcodebuild -exportArchive -archivePath "$archive" \
  -exportPath "$work/export" -exportOptionsPlist "$options" "${auth[@]}"
if [[ $destination == export ]]; then
  cd "$work"
  API_PRIVATE_KEYS_DIR="$work" xcrun altool --upload-app -f "$work/export/TeamWorkloop.ipa" \
    --type ios --api-key "$KEY_ID" --api-issuer "$ISSUER"
fi
