# Rust-Spike: Läuft Rust std auf Android 4.2.2 (API 17)? (2026-12-11)

Eigentümerentscheidung 2026-12-12: WebView-Kiosk zurückfahren, alle Kiosk-Apps
künftig komplett in Rust („in Rust oder ähnliches"). Dieses Projekt verifiziert
die Grundvoraussetzung, bevor wir den Grafana-Viewer bauen.

## Hintergrund

- Xoom MZ601 = Android 4.2.2 (CM10.1) = **API 17**.
- Rusts offizielles Android-Minimum ist inzwischen **API 21** (rust-lang/rust#128416
  entfernte die Compat-Hacks für ältere APIs). **Bis einschließlich Rust 1.82**
  enthielt std diese Hacks (u. a. getauxval-Fallback) → API 17 lauffähig.
- CM10.2 (Android 4.3) existiert nicht für everest (0 Builds im CyanogenMod-Archiv)
  → kein Reflash-Pfad; deshalb Rust 1.82.0 pinnen.

## Toolchain (Mac, arm64)

- rustup mit **Default-Toolchain 1.82.0** (gepinnt), Target `armv7-linux-androideabi`
- **NDK r23b** (23.1.7779620) in `$ANDROID_HOME/ndk/23.1.7779620` — letzte
  NDK-Linie mit API<19-Support; Sysroot enthält libs für API 16–31; Binaries
  x86_64, laufen via Rosetta
- Linker: `ndk/…/bin/armv7a-linux-androideabi17-clang` (setzt API 17 automatisch)
- **Temurin JDK 11**: `~/toolchains/jdk-11.0.33.1+1/Contents/Home`
  (javac --release 8, d8, apksigner, keytool)
- SDK build-tools 28.0.3 (aapt v1, zipalign), platform android-17, debug.keystore

## Was der Spike macht

`apps/rust-spike/`: minimale Java-Shell (`SpikeActivity`, dunkles Vollbild-Text)
lädt `librustspike.so` per JNI und zeigt die Rust-Antwort. Rust testet gezielt
std-Teile, die auf 2013er-bionic kritisch sind: **Thread + mpsc** (pthreads/futex),
**SystemTime** (clock_gettime — gibt es erst ab API 17), **Heap/format!**.
Ergebnis zusätzlich per `__android_log_print` nach Logcat (Tag `RustSpike`)
→ maschinell nachweisbar ohne OCR.

## Bauen

```bash
cd apps/rust-spike
source ~/.cargo/env
export ANDROID_HOME=/usr/local/share/android-commandlinetools
export JAVA_HOME="$HOME/toolchains/jdk-11.0.33.1+1/Contents/Home"
./build.sh        # → spike.apk
```

## Geraetetest (ausstehend — Tablet war per ADB offline)

```bash
adb connect <tablet-ip>:5555        # oder USB-Kabel; .166 war refused
adb install -r spike.apk
adb shell am start -n homelab.rustspike/.SpikeActivity
adb logcat -s RustSpike
```

**Grün:** Activity startet, Text „Rust std laeuft auf Android 4.2.2 (API 17)!"
erscheint, Logcat zeigt die RustSpike-Zeilen → dann Grafana-Viewer komplett in Rust.
**Rot:** UnsatisfiedLinkError/Crash/leere Rückgabe → Fallbacks: inoffizielle
everest-ROMs (XDA) oder Java-Route.

## Verifikations-Stand vor Geraetetest (2026-12-11)

- Build komplett grün: `spike.apk` 176 KB (classes.dex + `lib/armeabi-v7a/librustspike.so` 270 KB, ARM EABI5, stripped)
- **`getauxval` NICHT als dynamisches Symbol** — genau der 1.82-Compat-Shim; kein
  Loader-Fehler zu erwarten
- NEEDED nur `liblog.so`, `libdl.so`, `libc.so` — alle seit API 17 vorhanden
- Signatur (v1, debug.keystore) verifiziert
- Stolperfalle unterwegs: `c_char` ist auf arm32 **u8**, nicht i8 (Logcat-FFI)

## Folgeprojekt (bei Grün)

Grafana-Viewer komplett in Rust (NativeActivity + GLES2; egui/eframe auf
Tegra 2/1 GB RAM testen, Fallback: schlanke eigene Renderloop über das
`ndk`-crate). Backend: Prometheus `http://192.168.1.160:30724` (offen, kein Token).
