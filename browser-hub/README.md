# Browser-Hub — zentrale Schnittstelle im Heimnetz

Eigentümer-Entscheidung 2026-12-16: **Browser statt Kiosk-App** (Xoom behält
seinen Rust-Grafana-Viewer, der Rest läuft über Browser).

## Architektur
- **Zentrum:** Home Assistant `http://192.168.1.150:8123` (Steuerung + Monitoring,
  bettet Grafana-Dashboards als iframe-Karten ein — eine URL für alles).
- **Hub-Seite:** `hub.html` — einfache Link-Seite ohne JS, läuft auf jedem
  Browser (auch alten). Geplant: nginx-Pod auf k3s (kali) mit NodePort.
- **Grafana:** anonyme Viewer-Rolle + `allow_embedding` (LAN-only), Dashboards
  per `?kiosk`-URL im Vollbild.

## Offen / Arbeitsschritte
1. [ ] Grafana anonym + allow_embedding (kali, kube-prometheus-stack, ConfigMap
   oder helm values; Pod-Restart nötig). Danach UIDs in hub.html eintragen
   (`/api/search` liefert sie) und iframe-Karten in HA anlegen.
2. [ ] HA-Login klären (Eigentümer, Tresor/Vaultwarden-Creds) — TODO.md-Eintrag.
3. [ ] Hub deployen (k3s nginx-Pod + NodePort, Manifest hier im Ordner ablegen).
4. [ ] Nexus 7: Fennec installieren (APK in ~/Downloads, adb über WLAN .168:5555),
   Hub als Startseite/Lesezeichen. Voraussetzungen Eigentümer am Gerät:
   Aufwecken, „ADB über Netzwerk" an, „WLAN im Ruhemodus = Immer", „Wach bleiben"
   beim Laden (Doze-Fix), DHCP-Reservierung .168 empfohlen.
5. [ ] Handys: Hub-URL als Lesezeichen (ggf. QR-Code).

## Stolpersteine
- Nexus 7 Doze: Display aus → WLAN stumm (s. journal wissen/geraete/nexus7-grouper.md).
- Keychain-Sperre nach Reboot blockt Agent-SSH zu kali/NAS (Eigentümer entsperrt).
- Grafana-Änderungen: configmap-reload erfasst nur Prometheus-Config; grafana.ini
  braucht Pod-Restart.

## Manifeste (2026-12-17)
Hub-Deployment + Service: **~/git/k8s-manifests/homelab/** (k8s/-Ordner hier
abgelöst). hub.html bleibt hier die Inhalt-Quelle; Rollout der ConfigMap:
`~/git/k8s-manifests/scripts/deploy-hub-cm.sh`.
