#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
src=android/app/src/main/java/br/com/hspocketcontroller
kotlinc "$src/Protocol.kt" "$src/Connection.kt" tests/ProtocolTest.kt -include-runtime -d "$tmp/test.jar"
java -jar "$tmp/test.jar"
