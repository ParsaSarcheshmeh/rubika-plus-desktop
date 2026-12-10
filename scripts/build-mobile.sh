#!/usr/bin/env bash
set -euo pipefail

TARGET="${1:-android}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

export JAVA_HOME="${JAVA_HOME:-$HOME/Android/jdk}"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
if [[ -z "${NDK_HOME:-}" ]] && [[ -d "$ANDROID_HOME/ndk" ]]; then
  NDK_VER="$(ls -1 "$ANDROID_HOME/ndk" | sort -V | tail -n 1 || true)"
  if [[ -n "$NDK_VER" ]]; then
    export NDK_HOME="$ANDROID_HOME/ndk/$NDK_VER"
  fi
fi
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/cmdline-tools/latest/bin:$PATH"

echo "=== Building frontend bundle (Living Mobile UI) ==="
npm run build

if [[ "$TARGET" == "android" ]]; then
  if [[ ! -d "$ANDROID_HOME" ]] || [[ -z "${NDK_HOME:-}" ]] || [[ ! -d "$NDK_HOME" ]]; then
    echo "ERROR: ANDROID_HOME and NDK_HOME must be set to build Android APKs."
    exit 1
  fi
  rustup target add aarch64-linux-android >/dev/null 2>&1 || true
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
