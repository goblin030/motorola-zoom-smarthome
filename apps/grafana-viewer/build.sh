#!/bin/sh
# Grafana-Viewer-APK — komplett Rust (NativeActivity), kein Java/dex noetig.
# Aufruf:
#   export ANDROID_HOME=/opt/homebrew/share/android-commandlinetools
#   ./build.sh   (rustc 1.82.0 als rustup-default, NDK r23b, build-tools 28.0.3)
set -e
cd "$(dirname "$0")"

SDK="$ANDROID_HOME"
BT="$SDK/build-tools/28.0.3"
PLATFORM="$SDK/platforms/android-17/android.jar"
OUT=build
rm -rf "$OUT"
mkdir -p "$OUT/apkroot/lib/armeabi-v7a"

# 1. Rust -> libmain.so (armv7, API 17)
cargo build --release --target armv7-linux-androideabi
cp target/armv7-linux-androideabi/release/libmain.so "$OUT/apkroot/lib/armeabi-v7a/"

# 2. Manifest kompilieren + APK packen
"$BT/aapt" package -f -M app/AndroidManifest.xml -I "$PLATFORM" \
  -F "$OUT/gv-unsigned.apk"
(cd "$OUT/apkroot" && "$BT/aapt" add "../gv-unsigned.apk" lib/armeabi-v7a/libmain.so)

# 3. zipalign + signieren (SDK-Debug-Keystore)
"$BT/zipalign" -f 4 "$OUT/gv-unsigned.apk" "$OUT/gv-aligned.apk"
"$BT/apksigner" sign --ks "$SDK/debug.keystore" --ks-pass pass:android \
  --key-pass pass:android --out grafana-viewer.apk "$OUT/gv-aligned.apk"

echo "Fertig: $(pwd)/grafana-viewer.apk"
