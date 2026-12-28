# Kiosk-App fürs Smart-Home-Dashboard

Eigene minimale App (`com.smarthome.kiosk`), gebaut ohne Gradle — nur Android SDK nötig.

## Was die App macht
- WebView im Vollbild (keine Status-/Nav-Leiste)
- Lädt Launcher-URL (in `KioskActivity.java` -> `DASHBOARD_URL` konfigurieren).
  Aktuell: `http://192.168.1.150/kiosk.html` — **feste IP**, da Android 4.2 kein mDNS kann.
  Von dort: Mistral Chat (`http://192.168.1.150:8081/`, siehe `doku/mistral-kiosk.md`)
  oder HA-Dashboard (`http://192.168.1.150:8123/lovelace`, siehe `doku/home-assistant-nas.md`)
- JavaScript + LocalStorage an (für Home Assistant nötig)
- Bildschirm bleibt an (WakeLock + FLAG_KEEP_SCREEN_ON)
- Startet automatisch nach Boot (BootReceiver, BOOT_COMPLETED)
- Ist als HOME-Launcher registriert (Home-Button -> App wählen -> "Immer")

## Bauen (auf dem Mac)
```bash
# Voraussetzungen: JDK 8 (z.B. /tmp/jdk8/Contents/Home), Android SDK commandlinetools
cd config/kiosk-app
JAVA_HOME=/tmp/jdk8/Contents/Home ANDROID_HOME=/opt/homebrew/share/android-commandlinetools ./build.sh
# Ergebnis: app-kiosk.apk
```

## Installieren auf dem Tablet
```bash
adb -s 192.168.1.166:5555 install -r config/kiosk-app/app-kiosk.apk
# App starten:
adb -s 192.168.1.166:5555 shell 'am start -n com.smarthome.kiosk/.KioskActivity'
# Beim Home-Button "SmartHome Kiosk" als "Immer" wählen
```

## Dashboard-URL ändern
In `app/src/main/java/com/smarthome/kiosk/KioskActivity.java` die Konstante
`DASHBOARD_URL` anpassen, neu bauen, neu installieren.
