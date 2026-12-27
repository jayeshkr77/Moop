#!/usr/bin/env bash
# Builds the web interface, the server and the Android app, in that order.
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/android-env.sh

(cd web && npm ci --silent && npm run -s build)
(cd server && cargo build --release --target aarch64-linux-android)

# Android only allows programs to run from the native library folder, which requires lib*.so.
libs=android/app/src/main/jniLibs/arm64-v8a
mkdir -p $libs
cp server/target/aarch64-linux-android/release/moop $libs/libmoop.so

# The Termux base system. It is data, but the native library folder is the simplest place
# the server can read it from.
release=2026.12.27-r1
checksum=92cdf1e22687cf116b5d8faac6748c47afc3ebd29ec3d7e8c7502a107aa46554
if ! echo "$checksum  $libs/libbootstrap.so" | sha256sum --check --status 2>/dev/null; then
  curl -fL -o $libs/libbootstrap.so \
    "https://github.com/termux/termux-packages/releases/download/bootstrap-$release%2Bapt.android-7/bootstrap-aarch64.zip"
  echo "$checksum  $libs/libbootstrap.so" | sha256sum --check
fi

(cd android && ./gradlew --console=plain -q assembleDebug)
ls -l android/app/build/outputs/apk/debug/app-debug.apk
