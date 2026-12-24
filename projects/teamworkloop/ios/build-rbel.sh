#!/bin/bash
set -eu
cd "$SRCROOT"
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"
case "$PLATFORM_NAME" in
  iphoneos) target=aarch64-apple-ios ;;
  iphonesimulator) target=aarch64-apple-ios-sim ;;
  *) exit 1 ;;
esac
# Cargo's startup image generator runs on the Mac, not the phone.
unset SDKROOT CC CXX CFLAGS CXXFLAGS MACOSX_DEPLOYMENT_TARGET
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
profile=debug
if [[ "$CONFIGURATION" == Release ]]; then profile=release; fi
cargo build --locked --target "$target" --profile "${profile/debug/dev}"
mkdir -p "target/$PLATFORM_NAME"
cp "$CARGO_TARGET_DIR/$target/$profile/libteamworkloop_ios.a" "target/$PLATFORM_NAME/"
