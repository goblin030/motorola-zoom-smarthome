# Home Assistant auf der Synology DS920+ (2026-12-03)

Home Assistant läuft als Container im **Container Manager** der DS920+
("store-bhc", 192.168.1.150) und ist die Dashboard-Quelle für den
Motorola-Zoom-Kiosk.

## Container

- Image: `ghcr.io/home-assistant/home-assistant:stable` (2.48 GB)
- Name: `homeassistant`, Restart-Policy: `unless-stopped`
- Netzwerk: **Host** (`--network host`) → Port **8123** direkt auf der NAS
- Volume: `/volume1/docker/homeassistant` → `/config`
- Env: `TZ=Europe/Berlin`

## URL

- Dashboard/Onboarding: **http://192.168.1.150:8123** (HTTP 302 → `/onboarding` beim Erststart)
- Lovelace: `http://192.168.1.150:8123/lovelace`
- Feste IP nötig, weil Android 4.2 (CM 10.1) kein mDNS auflösen kann.

## Anlage per SSH (Docker-Socket ist root-only → sudo nötig)

```bash
D=/var/packages/ContainerManager/target/usr/bin/docker
sudo $D pull ghcr.io/home-assistant/home-assistant:stable
sudo $D run -d --name homeassistant --restart unless-stopped --network host \
  -v /volume1/docker/homeassistant:/config -e TZ=Europe/Berlin \
  ghcr.io/home-assistant/home-assistant:stable
```

Das DSM-Passwort für `sudo` wurde per SSH-Stdin aus einer FIFO geliefert
(Passwort nie in Logs/Dateien/Chat). Verifiziert: `curl http://192.168.1.150:8123/` → 302.

## Onboarding

**Erledigt 2026-12-03**: Owner-Account angelegt. `/` und `/lovelace` → HTTP 200,
`/volume1/docker/homeassistant` mit `configuration.yaml` + `home-assistant_v2.db` befüllt.
Der Kiosk lädt damit sofort das Dashboard.
