#!/usr/bin/env bash
set -euo pipefail

# Universal Tauri v2 Mobile Build Script (Android APK/AAB & iOS)
# Usage:
#   ./scripts/build-mobile.sh android   # Build signed/unsigned Android APK
#   ./scripts/build-mobile.sh ios       # Build iOS app (macOS + Xcode required)

TARGET="${1:-android}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "=== Building frontend bundle (Living Mobile UI) ==="
npm run build

if [[ "$TARGET" == "android" ]]; then
  if [[ -z "${ANDROID_HOME:-}" ]] || [[ -z "${NDK_HOME:-}" ]]; then
    echo "ERROR: ANDROID_HOME and NDK_HOME must be set to build Android APKs."
    echo "Install Android SDK + NDK (r26+) + JDK 17, then run:"
    echo "  rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android"
    echo "  export ANDROID_HOME=\$HOME/Android/Sdk"
    echo "  export NDK_HOME=\$ANDROID_HOME/ndk/<version>"
    echo "  ./scripts/build-mobile.sh android"
    exit 1
  fi

  rustup target add aarch64-linux-android armv7-linux-androideabi >/dev/null 2>&1 || true

  if [[ ! -d "src-tauri/gen/android" ]]; then
    echo "=== Initializing Tauri v2 Android project ==="
    npx tauri android init
  fi

  echo "=== Building Android APK (aarch64) ==="
  npx tauri android build --apk --target aarch64 --config src-tauri/tauri.mobile.conf.json
elif [[ "$TARGET" == "ios" ]]; then
  if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "ERROR: iOS builds require macOS with Xcode installed."
    exit 1
  fi
  rustup target add aarch64-apple-ios aarch64-apple-ios-sim >/dev/null 2>&1 || true
  if [[ ! -d "src-tauri/gen/apple" ]]; then
    npx tauri ios init
  fi
  npx tauri ios build --config src-tauri/tauri.mobile.conf.json
else
  echo "Usage: $0 [android|ios]"
  exit 1
fi
