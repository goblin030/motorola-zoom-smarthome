#!/bin/sh
# Baut die Kiosk-APK ohne Gradle (nur SDK nötig).
# Aufruf: JAVA_HOME=/tmp/jdk17/Contents/Home ANDROID_HOME=/opt/homebrew/share/android-commandlinetools ./build.sh
set -e
cd "$(dirname "$0")"

SDK="$ANDROID_HOME"
JAVAC="$JAVA_HOME/bin/javac"
D8="$SDK/build-tools/28.0.3/d8"
AAPT="$SDK/build-tools/28.0.3/aapt"
ZIPALIGN="$SDK/build-tools/28.0.3/zipalign"
APKSIGNER="$SDK/build-tools/28.0.3/apksigner"

APP=app/src/main
OUT=build
rm -rf "$OUT"
mkdir -p "$OUT/classes"

# 1. Java -> Klassen
"$JAVAC" -source 1.7 -target 1.7 -encoding UTF-8 \
  -bootclasspath "$SDK/platforms/android-17/android.jar" \
  -d "$OUT/classes" \
  "$APP"/java/com/smarthome/kiosk/*.java

# 2. classes -> classes.dex
"$D8" --lib "$SDK/platforms/android-17/android.jar" --release \
  --output "$OUT" "$OUT/classes/com/smarthome/kiosk/"*.class

# 3. Manifest kompilieren + APK packen
"$AAPT" package -f -m \
  -J "$OUT/gen" -M "$APP/AndroidManifest.xml" \
  -I "$SDK/platforms/android-17/android.jar"
"$AAPT" package -f \
  -M "$APP/AndroidManifest.xml" \
  -I "$SDK/platforms/android-17/android.jar" \
  -F "$OUT/kiosk-unsigned.apk"
mkdir -p "$OUT/dexroot"
cp "$OUT/classes.dex" "$OUT/dexroot/classes.dex"
(cd "$OUT/dexroot" && "$AAPT" add "../kiosk-unsigned.apk" classes.dex)

# 4. zipalign + signieren (Debug-Key)
"$ZIPALIGN" -f 4 "$OUT/kiosk-unsigned.apk" "$OUT/kiosk-aligned.apk"
DEBUG_KEYSTORE="${ANDROID_HOME}/debug.keystore"
if [ ! -f "$DEBUG_KEYSTORE" ]; then
  keytool -genkeypair -keystore "$DEBUG_KEYSTORE" -storepass android \
    -keypass android -alias androiddebugkey -dname "CN=Android Debug,O=Android,C=US" \
    -keyalg RSA -keysize 2048 -validity 10000
fi
"$APKSIGNER" sign --ks "$DEBUG_KEYSTORE" --ks-pass pass:android \
  --key-pass pass:android --out app-kiosk.apk "$OUT/kiosk-aligned.apk"

echo "Fertig: $(pwd)/app-kiosk.apk"
