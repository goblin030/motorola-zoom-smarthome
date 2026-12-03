# Flash-Anleitung — Motorola Xoom MZ601 (umts_everest)

Ziel: Alte Honeycomb-Firmware (Android 3.1) ersetzen durch CyanogenMod 10.0.0
(Android 4.1.2, stable) inkl. Root — als Basis für das Smart-Home-Dashboard.

## Ausgangszustand (vermessen am 2026-12-03)

| Eigenschaft | Wert |
|---|---|
| Modell | MZ601 (Motorola Xoom 3G, "umts_everest") |
| Seriennummer (adb/fastboot) | 02884187421fd657 |
| Stock-Firmware | Android 3.1, Build H.6.3-25-9 |
| Bootloader | 1048 |
| Root | nein (kein su) |
| ADB | über WLAN: `adb connect 192.168.1.165:5555` |
| Display | 1280x1600 (10,1") |

## Benötigte Dateien (lokal: ~/Downloads/moto-zoom-flash/)

| Datei | Quelle | Zweck |
|---|---|---|
| `cm-10.0.0-everest.zip` | archive.org, Item `cyanogenmod-archive`, `10.0.0/stable/` | CyanogenMod 10.0.0 stable (Android 4.1.2) für everest |
| `twrp-2.6.3.0-umts_everest.img` | dl.twrp.me/wingray/ | TWRP Recovery 2.6.3.0, passend für MZ601 |
| `gapps-jb-20130813-signed.zip` | archive.org, Item `afharchive_26_...` | Google Apps für CM10 (Android 4.1/4.2) |

## Ablauf

```bash
# 1. Tablet ins Fastboot bringen (vom Mac aus)
adb -s 192.168.1.165:5555 reboot bootloader
fastboot devices                      # 02884187421fd657  fastboot

# 2. Bootloader unlocken — LÖSCHT ALLE DATEN! Am Tablet bestätigen.
fastboot -s 02884187421fd657 oem unlock

# 3. TWRP flashen
fastboot -s 02884187421fd657 flash recovery twrp-2.6.3.0-umts_everest.img

# 4. In Recovery booten (Vol+ beim Einschalten halten, oder:)
fastboot -s 02884187421fd657 boot twrp-2.6.3.0-umts_everest.img

# 5. In TWRP: Wipe -> Factory Reset, dann per adb sideload flashen
adb sideload cm-10.0.0-everest.zip
adb sideload gapps-jb-20130813-signed.zip

# 6. Reboot System
```

## Nach dem Flash

- Erstes Booten dauert mehrere Minuten (Dalvik-Cache etc.)
- In CM10: Entwickleroptionen -> Root -> "Apps und ADB" aktivieren
- WLAN einrichten, dann `adb tcpip 5555` -> `adb connect <IP>:5555`
- Smart-Home-Dashboard-App installieren (z. B. Home Assistant Companion
  oder WebView-Kiosk-App)

## Bekannte Risiken

- Bootloader-Unlock löscht alle Daten (Fotos, Apps, Konten) — vorher sichern!
- TWRP 2.6.3.0 ist für die Xoom-Familie (wingray/stingray/everest) kompatibel
- Falls Bootloop: erneut in Recovery booten und Factory Reset wiederholen
