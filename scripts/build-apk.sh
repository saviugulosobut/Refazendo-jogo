#!/usr/bin/env bash
set -euo pipefail

project=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
mapfile -t upstream < "$project/upstream.lock"
source_dir="$project/.build/zalith"
patch="$project/patches/bloco-leve.patch"

if (( $# > 1 )) || [[ ${1:-} != "" && ${1:-} != --prepare ]]; then
    echo "Uso: $0 [--prepare]" >&2
    exit 2
fi

mkdir -p "$project/.build"
if [[ ! -e "$source_dir" ]]; then
    staging=$(mktemp -d "$project/.build/fetch.XXXXXXXX")
    trap 'rm -rf -- "$staging"' EXIT
    git -C "$staging" init -q
    git -C "$staging" remote add origin "${upstream[0]}"
    git -C "$staging" fetch --depth=1 origin "${upstream[1]}"
    git -C "$staging" checkout --quiet --detach "${upstream[1]}"
    git -C "$staging" apply -- "$patch"
    mv -T -- "$staging" "$source_dir"
    trap - EXIT
else
    if [[ ! -e "$source_dir/.git" ]] ||
        [[ $(git -C "$source_dir" rev-parse HEAD) != "${upstream[1]}" ]] ||
        { [[ ! -e "$source_dir/.bloco-desempenho" ]] &&
            ! git -C "$source_dir" apply --reverse --check -- "$patch"; }; then
        echo "Fonte existente incompatível. Mova $source_dir e execute novamente." >&2
        exit 1
    fi
fi

# Perfis, mods de desempenho e tema.
python3 "$project/scripts/aplicar-desempenho.py" "$source_dir"

# Rust lives in the fork, rather than in the downloaded upstream checkout.
core="$source_dir/LaunchCore"
mkdir -p "$core/src"
for file in Cargo.toml Cargo.lock OPENJDK-LICENSE src/lib.rs src/jli.rs; do
    if ! cmp -s "$project/rust/launch-core/$file" "$core/$file"; then
        cp -- "$project/rust/launch-core/$file" "$core/$file"
    fi
done

if [[ ${1:-} == --prepare ]]; then
    printf '%s\n' "$source_dir"
    exit 0
fi

: "${ANDROID_HOME:?Defina ANDROID_HOME com o caminho do Android SDK}"
: "${JAVA_HOME:?Defina JAVA_HOME com o caminho do JDK 21}"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/25.2.9519653"
apksigner="$ANDROID_HOME/build-tools/37.0.0/apksigner"
export PATH="$JAVA_HOME/bin:$PATH"
if [[ ! -f "$ANDROID_HOME/platforms/android-37.2/android.jar" ||
    ! -f "$ANDROID_NDK_HOME/source.properties" || ! -x "$apksigner" ]]; then
    echo "Instale a plataforma Android 37.2, Build Tools 37.0.0 e NDK 25.2.9519653." >&2
    exit 1
fi

# Build the optional client-side cape agent before packaging component assets.
bash "$project/scripts/build-cape-agent.sh"

# Link Rust into the same libpojavexec and linker namespace as the JVM bridges.
(
    cd -- "$core"
    cargo ndk -t arm64-v8a --platform 26 build --locked --release --target-dir target
)
archive="$core/target/aarch64-linux-android/release/libbloco_launch_core.a"
mkdir -p "$core/libs/arm64-v8a"
if ! cmp -s "$archive" "$core/libs/arm64-v8a/libbloco_launch_core.a"; then
    cp -- "$archive" "$core/libs/arm64-v8a/libbloco_launch_core.a"
fi

# Keep the local release key between builds so the APK can be updated in place.
umask 077
signing="$project/.build/signing"
if [[ ! -e "$signing" ]]; then
    staging=$(mktemp -d "$project/.build/signing.XXXXXXXX")
    trap 'rm -r -- "$staging"' EXIT
    openssl rand -hex 24 > "$staging/password"
    STORE_PASSWORD=$(<"$staging/password")
    export STORE_PASSWORD
    keytool -genkeypair -storetype PKCS12 -keystore "$staging/keystore.jks" \
        -storepass:env STORE_PASSWORD -alias bloco_leve -keyalg RSA -keysize 3072 \
        -validity 10000 -dname "CN=Bloco Leve"
    mv -T -- "$staging" "$signing"
    trap - EXIT
elif [[ ! -s "$signing/password" || ! -s "$signing/keystore.jks" ]]; then
    echo "Chave de assinatura incompleta em $signing. Restaure o par antes de continuar." >&2
    exit 1
fi
STORE_PASSWORD=$(<"$signing/password")
export STORE_PASSWORD
export KEY_PASSWORD="$STORE_PASSWORD"
export BLOCO_LEVE_KEYSTORE="$signing/keystore.jks"

cd -- "$source_dir"
build_log=$(mktemp "$project/.build/gradle-log.XXXXXXXX")
trap 'rm -f -- "$build_log"' EXIT
for attempt in 1 2 3; do
    if bash ./gradlew :ZalithLauncher:assembleRelease -Darch=arm64 --max-workers=2 2>&1 | tee "$build_log"; then
        break
    else
        statuses=("${PIPESTATUS[@]}")
    fi
    if (( statuses[1] != 0 )); then
        exit "${statuses[1]}"
    fi
    if (( attempt == 3 )) || ! grep -Fq "could not resolve plugin artifact 'org.gradle.toolchains.foojay-resolver-convention:" "$build_log"; then
        exit "${statuses[0]}"
    fi
    echo "Não foi possível baixar o plugin Java do Gradle. Nova tentativa em 15 segundos." >&2
    sleep 15
done
version=$(sed -n 's/^launcher_version_name=//p' ZalithLauncher/gradle.properties)
name=$(sed -n 's/^launcher_name=//p' ZalithLauncher/gradle.properties)
apk="ZalithLauncher/build/outputs/apk/release/$name-$version-arm64-v8a.apk"
"$apksigner" verify "$apk"
cp -- "$apk" "$project/.build/Bloco-Leve-arm64.apk"
printf '%s\n' "$project/.build/Bloco-Leve-arm64.apk"
