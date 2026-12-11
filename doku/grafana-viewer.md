# Grafana-Viewer (Rust, NativeActivity) — Xoom Homelab-Monitor (2026-12-11)

Erste komplett in Rust gebaute Kiosk-App für den Xoom (Android 4.2.2/API 17,
Tegra 2, GLES2). Ersetzt langfristig die WebView-Seiten (`grafana.html`).

## Architektur (`apps/grafana-viewer/`)

```
android-activity 0.6 (native-activity)   — Activity/Events, kein Java nötig
  + eigenes EGL/GLES2 (src/egl.rs)       — klassischer API-9-Weg per rohem FFI
  + egui 0.30 / egui_glow (Es100)       — UI: Karten, Sparklines, Touch-Scroll
  + serde_json + std::net::TcpStream    — Prometheus-Client (HTTP/1.0, kein TLS)
```

Kein eframe/winit/glutin — siehe Lessons Learned. APK: 1,4 MB (libmain.so,
Manifest mit `hasCode="false"`, NativeActivity, INTERNET-Permission).
Datenquelle: Prometheus `http://192.168.1.160:30724` (offen, kein Token);
10 Panels (NAS CPU/RAM/Disk/Platten-Temp, kali CPU, FB WAN Down/Up,
FB Hosts aktiv, AppleTV online/ping), je Instant-Query + 1-h-Range (15-s-Step)
für Sparklines; Worker-Thread refresht alle 30 s, UI 1 s-Takt.

## Bauen + Deploy

```bash
cd apps/grafana-viewer
export ANDROID_HOME=/usr/local/share/android-commandlinetools
export JAVA_HOME="$HOME/toolchains/jdk-11.0.33.1+1/Contents/Home"
./build.sh                                  # → grafana-viewer.apk
adb connect 192.168.1.166:5555               # WLAN-ADB (Reboot des Tablets setzt tcpip zurück!)
adb install -r grafana-viewer.apk
adb shell am start -n homelab.grafanaviewer/android.app.NativeActivity
adb logcat -s GrafanaView
```

## Lessons Learned (Xoom-spezifisch, am Gerät verifiziert)

1. **eframe/glutin-EGL scheitert am 2011er libEGL**: `validate_display:
   EGL_BAD_DISPLAY`, danach `called glGetString but it not loaded`-Panic.
   Lösung: eigene EGL-Glue (eglGetDisplay(NULL) → RGBA8888/RGB565 →
   ES2-Context) + egui_glow direkt mit `ShaderVersion::Es100`.
2. **eglGetProcAddress liefert für CORE-Funktionen NULL** (EGL-Spec erlaubt
   das!) — glGetString & Co. hängen als Symbole in `libGLESv2.so` und müssen
   per `dlsym` geholt werden. `egl::gl_loader` = eglGetProcAddress →
   dlsym-Fallback. (Das war auch die eigentliche Todesursache des
   eframe-Laufs.)
3. **SIGILL auf ARM = Rust panic-abort-Signatur** — nicht sofort als
   CPU-Instruktionen fehldeutung (sieht leicht nach NEON-auf-Tegra-2 aus).
4. **pixels_per_point NACH `ctx.run()` lesen** und mit demselben Wert
   tessellieren, sonst epaint-Warnung + unscharfer Text.
5. **MSRV-Pinning-Saga (rustc 1.82, Cargo.lock ist gepflegt und committet)**:
   `rust-version = "1.82"` + einmal `cargo +stable update` (MSRV-aware),
   danach 15 Einzel-Pins für Edition-2024/MSRV-Ausreißer: idna_adapter/idna/
   url/utf8_iter, indexmap/toml_edit/proc-macro-crate, cc/jobserver,
   ahash/getrandom, jni/android-activity/webbrowser, image/moxcms,
   ab_glyph/owned_ttf_parser/ttf-parser, icu-Kette. Regel: Versionsfehler →
   `cargo +stable tree -i <pkg>@<ver>` zeigt den Eltern, der mitgepinnt
   werden muss.
6. `dl_iterate_phdr`-Stub (API 21+) gehört in jede App (siehe doku/rust-spike.md).

## Offen / nächster Schritte

- Optik auf dem Gerät prüfen (Zoom 1.6, Kartenlayout, Sparklines) und
  kali-CPU-Query verifizieren (`instance="192.168.1.160:9100"`) — ggf. Job-Label anpassen.
- Bildschirm dauerhaft an: CM-Entwickleroptionen „Aktiv bleiben" (während
  Laden) — NativeActivity setzt kein Java-Keep-Screen-On-Flag.
- App-Icon + Launcher-Integration (eigene Kachel statt WebView-Kiosk).
- Danach: HA-Client (braucht Long-Lived Token), nativer Launcher, Mistral-Chat.
