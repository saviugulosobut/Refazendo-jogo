#!/usr/bin/env bash
set -euo pipefail
project=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
: "${JAVA_HOME:?Set JAVA_HOME to JDK 21}"
bash "$project/scripts/build-cape-agent.sh"
tmp=$(mktemp -d "$project/.build/cape-agent-test.XXXXXXXX")
trap 'rm -rf -- "$tmp"' EXIT
mapfile -t sources < <(find "$project/java/cape-agent/test" -name '*.java' -print)
"$JAVA_HOME/bin/javac" --release 8 -d "$tmp" "${sources[@]}"
"$JAVA_HOME/bin/java" -Dbloco.cape.player=12345678123412341234123456789abc -Dbloco.cape.url=http://127.0.0.1:12345/textures/0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef -javaagent:"$project/.build/zalith/ZalithLauncher/src/main/assets/components/launcher/BlocoCapeAgent.jar" -cp "$tmp" CapeAgentTest
