#!/usr/bin/env bash
# Runs the server's tests on the connected phone, where the server really runs.
set -euo pipefail
cd "$(dirname "$0")/../server"
source ../scripts/android-env.sh
adb="${ANDROID_HOME//\\//}/platform-tools/adb"
remote=/data/local/tmp/moop-tests
export MSYS_NO_PATHCONV=1
trap '"$adb" shell rm -rf $remote' EXIT
"$adb" shell mkdir -p $remote
cargo test --target aarch64-linux-android --workspace --no-run --message-format=json |
  python -c 'import json,sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("executable") and m["profile"]["test"]: print(m["executable"].replace("\\", "/"))' |
  tr -d '\r' | while read -r binary; do
    echo "== $(basename "$binary")"
    "$adb" push -q "$binary" $remote/test >/dev/null </dev/null
    "$adb" shell "cd $remote && chmod 755 test && TMPDIR=$remote ./test --color never" </dev/null
  done
