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
export ANDROID_HOME=/opt/homebrew/share/android-commandlinetools
export JAVA_HOME="$HOME/toolchains/jdk-11.0.33.1+1/Contents/Home"
./build.sh        # → spike.apk
```

## Geraetetest: GRÜN (2026-12-11, per USB-ADB, danach WLAN-ADB)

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

## Ergebnis des Geraetetests (2026-12-11)

- **1. Lauf ROT:** Loader-Absturz — `cannot locate symbol "dl_iterate_phdr"`,
  d. h. Rust-std/Unwinder 1.82 referenzieren `dl_iterate_phdr` hart, das
  Symbol existiert in bionic erst ab **API 21** (Android 5). Der Xoom-Linker
  (Android 4.2) meldet hart-undefinierte Symbole beim dlopen.
- **Fix:** Stub `dl_iterate_phdr` direkt in der App-Lib (Callback nie aufrufen,
  Rueckgabe 0) → Backtraces leer, Laden ok. **Dieser Stub gehört ab jetzt in
  jede Rust-App fuer dieses Geraet** (spaeter in eine gemeinsame Lib auslagern).
- **2. Lauf GRÜN:** App startet, `adb logcat -s RustSpike` zeigt die std-Checks
  vom Geraet (PID 3455): Thread+mpsc acc=93.749.962.500 (arithmetisch exakt
  korrekt), clock_gettime 1.797.024.736 s seit Epoch (plausibel für 2026-12),
  Heap/Vec ok. Kein dlopen-/FATAL-Fehler mehr.
- Alle übrigen UND-Symbole der .so (clock_gettime, lseek64, dl_unwind_find_exidx,
  pthread_*, …) wurden vom 4.x-Linker erfolgreich aufgeloest — kein weiteres
  API-21-Symbol aufgetaucht.
- **WLAN-ADB wieder aktiv:** `adb tcpip 5555` gesetzt, `192.168.1.166:5555`
  verbunden und verifiziert (Achtung: geht nach einem Reboot des Tablets wieder
  verloren, dann einmal per USB reaktivieren).

## Folgeprojekt (bei Grün)

Grafana-Viewer komplett in Rust (NativeActivity + GLES2; egui/eframe auf
Tegra 2/1 GB RAM testen, Fallback: schlanke eigene Renderloop über das
`ndk`-crate). Backend: Prometheus `http://192.168.1.160:30724` (offen, kein Token).
