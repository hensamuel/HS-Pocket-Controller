#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
src=android/app/src/main/java/br/com/hspocketcontroller
kotlinc "$src/Protocol.kt" "$src/Connection.kt" "$src/InputQueue.kt" tests/ProtocolTest.kt -include-runtime -d "$tmp/test.jar"
java -jar "$tmp/test.jar"
kotlinc "$src/Protocol.kt" "$src/CameraSettings.kt" "$src/InputQueue.kt" tests/CameraQueueTest.kt -include-runtime -d "$tmp/camera.jar"
java -jar "$tmp/camera.jar"
