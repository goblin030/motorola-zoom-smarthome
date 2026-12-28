#!/bin/sh
# Spike-APK: Rust-std-Test auf Android 4.2.2 (API 17, Xoom/CM10.1).
# Aufruf:
#   export ANDROID_HOME=/opt/homebrew/share/android-commandlinetools
#   export JAVA_HOME=$HOME/toolchains/jdk-11.0.33.1+1/Contents/Home
#   ./build.sh
# Voraussetzungen: rustc 1.82.0 (rustup default), NDK r23b im SDK, SDK build-tools 28.0.3.
set -e
cd "$(dirname "$0")"

SDK="$ANDROID_HOME"
BT="$SDK/build-tools/28.0.3"
PLATFORM="$SDK/platforms/android-17/android.jar"
OUT=build
rm -rf "$OUT"
mkdir -p "$OUT/classes" "$OUT/dexroot" "$OUT/apkroot/lib/armeabi-v7a"

# 0. Rust -> librustspike.so (armv7, API 17 via NDK-Linker-Wrapper)
cargo build --release --target armv7-linux-androideabi
cp target/armv7-linux-androideabi/release/librustspike.so "$OUT/apkroot/lib/armeabi-v7a/"

# 1. Java -> Klassen (Java 8-Bytecode, android-17-Platform als Classpath)
"$JAVA_HOME/bin/javac" --release 8 -encoding UTF-8 -cp "$PLATFORM" \
  -d "$OUT/classes" \
  app/java/homelab/rustspike/SpikeActivity.java

# 2. Klassen -> classes.dex
"$BT/d8" --release --lib "$PLATFORM" --min-api 17 \
  --output "$OUT" "$OUT/classes/homelab/rustspike/"*.class

# 3. Manifest kompilieren + APK packen (native Lib mit hinein)
"$BT/aapt" package -f -M app/AndroidManifest.xml -I "$PLATFORM" \
  -F "$OUT/spike-unsigned.apk"
cp "$OUT/classes.dex" "$OUT/dexroot/classes.dex"
(cd "$OUT/dexroot" && "$BT/aapt" add "../spike-unsigned.apk" classes.dex)
(cd "$OUT/apkroot" && "$BT/aapt" add "../spike-unsigned.apk" lib/armeabi-v7a/librustspike.so)

# 4. zipalign + signieren (SDK-Debug-Keystore)
"$BT/zipalign" -f 4 "$OUT/spike-unsigned.apk" "$OUT/spike-aligned.apk"
"$BT/apksigner" sign --ks "$SDK/debug.keystore" --ks-pass pass:android \
  --key-pass pass:android --out spike.apk "$OUT/spike-aligned.apk"

echo "Fertig: $(pwd)/spike.apk"
