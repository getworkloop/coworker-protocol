#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
device=${1:?Pass a booted iPhone simulator UDID}
xcodegen generate
xcodebuild -scheme TeamWorkloop -configuration Debug -destination "id=$device" \
  "PATH=$PATH" "CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}" -derivedDataPath "$PWD/target/test" \
  PRODUCT_BUNDLE_IDENTIFIER=com.getworkloop.teamworkloop.smoke \
  'SWIFT_ACTIVE_COMPILATION_CONDITIONS=DEBUG SIMULATOR_TEST' build
deno run -A test_simulator.ts "$device" \
  "$PWD/target/test/Build/Products/Debug-iphonesimulator/TeamWorkloop.app"
