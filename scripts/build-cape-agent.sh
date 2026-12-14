#!/usr/bin/env bash
set -euo pipefail
project=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
source_dir="$project/.build/zalith"
injector="$source_dir/ZalithLauncher/src/main/assets/components/auth_libs/authlib-injector.jar"
target="$source_dir/ZalithLauncher/src/main/assets/components/launcher/BlocoCapeAgent.jar"
tmp=$(mktemp -d "$project/.build/cape-agent.XXXXXXXX")
trap 'rm -rf -- "$tmp"' EXIT
mkdir -p "$tmp/classes"
"$JAVA_HOME/bin/javac" --release 8 -cp "$injector" -d "$tmp/classes" "$project/java/cape-agent/src/bloco/cape/CapeAgent.java"
(cd "$tmp/classes" && "$JAVA_HOME/bin/jar" xf "$injector" moe/yushi/authlibinjector/internal/org/objectweb/asm META-INF/licenses/asm.txt META-INF/licenses/authlib-injector.txt)
printf 'Manifest-Version: 1.0\nPremain-Class: bloco.cape.CapeAgent\n\n' > "$tmp/manifest"
"$JAVA_HOME/bin/jar" cfm "$tmp/agent.jar" "$tmp/manifest" -C "$tmp/classes" .
cp -- "$tmp/agent.jar" "$target"
