#!/usr/bin/env bash
# Builds dist/kubiko.apk without Gradle. Needs: Rust, a JDK, Android SDK + NDK.
#   rustup target add aarch64-linux-android armv7-linux-androideabi
#   ANDROID_HOME=/path/to/sdk bash android/build.sh
# ABIS="x86_64" builds for an emulator. KEYSTORE/KEYSTORE_PASS sign a release.
set -euo pipefail
cd "$(dirname "$0")/.."

SDK="${ANDROID_HOME:?set ANDROID_HOME to your Android SDK}"
SDK="${SDK//\\//}"
NDK="${ANDROID_NDK_HOME:-$(ls -d "$SDK"/ndk/* | sort -V | tail -1)}"
TOOLS="$(ls -d "$SDK"/build-tools/* | sort -V | tail -1)"
JAR="$(ls -d "$SDK"/platforms/android-* | sort -V | tail -1)/android.jar"
ABIS="${ABIS:-arm64-v8a armeabi-v7a}"

EXE="" CMD="" BAT=""
case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*) HOST=windows-x86_64 EXE=.exe CMD=.cmd BAT=.bat ;;
  Darwin) HOST=darwin-x86_64 ;;
  *) HOST=linux-x86_64 ;;
esac
BIN="$NDK/toolchains/llvm/prebuilt/$HOST/bin"

OUT=target/apk
rm -rf "$OUT"
mkdir -p "$OUT/stage" "$OUT/classes" dist

for abi in $ABIS; do
  case "$abi" in
    arm64-v8a)   triple=aarch64-linux-android   clang=aarch64-linux-android26-clang ;;
    armeabi-v7a) triple=armv7-linux-androideabi clang=armv7a-linux-androideabi26-clang ;;
    x86_64)      triple=x86_64-linux-android    clang=x86_64-linux-android26-clang ;;
    *) echo "unknown ABI $abi" >&2; exit 1 ;;
  esac
  var="CARGO_TARGET_$(echo "$triple" | tr 'a-z-' 'A-Z_')_LINKER"
  # 16 KB page alignment is required by new Android devices.
  env "$var=$BIN/$clang$CMD" RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384 ${RUSTFLAGS:-}" \
    cargo rustc --release --lib --target "$triple" --crate-type cdylib
  mkdir -p "$OUT/stage/lib/$abi"
  cp "target/$triple/release/libkubiko.so" "$OUT/stage/lib/$abi/"
done

"$TOOLS/aapt2$EXE" compile --dir android/res -o "$OUT/res.zip"
"$TOOLS/aapt2$EXE" link -I "$JAR" --manifest android/AndroidManifest.xml -o "$OUT/unsigned.apk" "$OUT/res.zip"
javac --release 11 -classpath "$JAR" -d "$OUT/classes" android/java/*.java
"$TOOLS/d8$BAT" --release --min-api 26 --lib "$JAR" --output "$OUT/stage" $(find "$OUT/classes" -name '*.class')
jar uf "$OUT/unsigned.apk" -C "$OUT/stage" .

"$TOOLS/zipalign$EXE" -f -P 16 4 "$OUT/unsigned.apk" "$OUT/aligned.apk"
if [ -z "${KEYSTORE:-}" ]; then
  KEYSTORE=target/debug.keystore KEYSTORE_PASS=android
  [ -f "$KEYSTORE" ] || keytool -genkeypair -keystore "$KEYSTORE" -storepass android -keypass android \
    -alias debug -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug"
fi
KS_PASS="$KEYSTORE_PASS" "$TOOLS/apksigner$BAT" sign --ks "$KEYSTORE" --ks-pass env:KS_PASS --out dist/kubiko.apk "$OUT/aligned.apk"
ls -l dist/kubiko.apk
