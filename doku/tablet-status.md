# Tablet-Status nach Flash (2026-12-03)

## Gerät
- **Motorola Xoom MZ601** ("umts_everest"), Seriennr. `02884187421fd657`
- Bootloader: **entsperrt** (`unlocked: yes`), Version 1048
- Display: 1280x1600 (10,1")

## Installierte Firmware
- **CyanogenMod 10.1-20140216-NIGHTLY-everest** (Android **4.2.2**, Jelly Bean)
- Quelle: archive.org, Item `cyanogenmod-archive`, `10.1/nightly/cm-10.1-20140216-NIGHTLY-everest.zip`
- **Root: aktiv** (su → uid=0, in CM unter Entwickleroptionen -> Root -> Apps+ADB)
- Recovery: **TWRP 2.6.3.0** (wingray-Image, MD5 gegen dl.twrp.me verifiziert, via rootjunkysdl.com gespiegelt)
- GApps: **installiert** (gapps-jb-20130813-signed.zip, kein Play Store)
- Kiosk-App `com.smarthome.kiosk` installiert, lädt **http://192.168.1.150:8123/lovelace**
  (Home Assistant auf der DS920+, feste IP wg. fehlendem mDNS unter Android 4.2)

## ADB-Zugang
- USB: `adb -s 02884187421fd657 shell` (USB-Debugging muss im CM-Menü erlaubt sein)
- **WLAN: `adb connect 192.168.1.166:5555`** (adb tcpip 5555 wurde gesetzt; IP kann sich ändern -> auf dem Tablet unter WLAN-Details nachsehen)
- Achtung: Nach `adb tcpip` erscheint ein neuer Zulassen-Dialog fürs TCP-Gerät!

## Gelernte Lektionen / Stolperfallen
- `fastboot boot <img>` ist auf dem Xoom-Bootloader **gesperrt** („Boot command not allowed")
- `fastboot reboot recovery` bootet manchmal einfach in den Stock-ROM -> notfalls TWRP per Tasten (Power 10s aus, dann **Lauter + Power**) starten
- Modernes fastboot (v37) kann am Xoom-Bootloader hängen -> **platform-tools r33** verwenden (/tmp/pt33)
- CM10.0.0 stable bootlooped mit `NullPointerException in ActivityManagerService.showBootMessage` / „BOOT FAILURE making display ready" -> **CM10.1 Nightly + sauberer Wipe (System/Data/Cache/Dalvik in TWRP) vor dem Flash** behebt das
- Stock-ROM (HC 3.2) verlangt SIM-Provisioning -> ohne SIM nicht nutzbar
- Wackeliges USB-Kabel verursacht Push-Abbrüche -> Kabel beim Push festhalten

## Nächste Schritte
1. GApps flashen (optional, für Play Store): TWRP -> Install -> gapps-jb-20130813-signed.zip
2. Smart-Home-Dashboard-App installieren (z. B. Home Assistant Companion / WebView-Kiosk)
3. Kiosk-Modus + Autostart einrichten, Gerät an die Wand montieren
