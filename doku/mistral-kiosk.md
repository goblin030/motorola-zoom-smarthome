# Mistral Chat auf dem Xoom-Kiosk (2026-12-03)

Das Tablet (Android 4.2) kann weder die Le-Chat-App (braucht Android 7+) noch
chat.mistral.ai im Uralt-Browser. Lösung: schlanker Proxy auf der NAS.

## Architektur

```
Xoom (Kiosk-WebView, ES5-Seite)
  -> http://192.168.1.150/kiosk.html        (Launcher: Mistral Chat + HA-Dashboard)
  -> http://192.168.1.150:8081/             (Chat-Seite, statisch)
  -> POST http://192.168.1.150:8081/chat    (gleiche Origin, kein CORS-Problem)
  -> Container "mistral-kiosk" auf DS920+    (python:3.12-alpine, server.py, stdlib only)
  -> https://api.mistral.ai/v1/chat/completions
```

## Container (DS920+)

- Image: `python:3.12-alpine`, Name: `mistral-kiosk`, restart `unless-stopped`
- Port: `-p 8081:8081`
- Volumes: `/volume1/homes/goblin030/mistral-kiosk:/app` (server.py + static/),
  `/volume1/.mistral-api-key:/key:ro`
- `server.py`: stdlib-only (`http.server` + `urllib`), serviert `static/` und
  proxied `POST /chat` an die Mistral-API. Nicht-streaming (kein SSE im Android-4.2-WebView).

## API-Key

- Liegt als `/volume1/.mistral-api-key` (root:root, chmod 600, außerhalb jedes Webroots),
  im Container read-only gemountet.
- Ablage im Tresor: `tresor/geraete/mistral-api.enc` + Keychain-Token `mistral-api/otacon`
  (abrufbar via `keychain-store get-silent mistral-api otacon`, ohne Prompt).
- Key landet nie auf dem Tablet und nie in Chat/Logs.

## Kiosk-App

`DASHBOARD_URL` = `http://192.168.1.150/kiosk.html` (Launcher mit zwei Kacheln).
Zurück-Taste im Kiosk geht in der WebView-Historie zurück zum Launcher.

## v2 (2026-12-03): Token-Auth + Tool-Ausführung auf dem Kali-Laptop

- **Auth**: Alle API/POST-Endpunkte verlangen `Authorization: Bearer <kiosk-proxy-token>`.
  Ohne Token → 401. Token liegt als `/volume1/.kiosk-proxy-token` (root, 600, ro-gemountet),
  im Tresor als `kiosk-proxy-token/otacon` (get-silent). Auf dem Tablet **nicht mehr per
  Hand** eingeben: Datei `/sdcard/kiosk-token.txt` (per `adb push`), die Kiosk-App liest
  sie über `JavascriptInterface Kiosk.getToken()` und reicht sie an die Seite weiter.
  Token-Rotation 2026-12-03 (v2) nach versehentlichem Auftauchen in Session-Logs.
- **UI-Fixes (2026-12-03)**: `windowSoftInputMode=adjustResize` (Tastatur verdeckt Eingabe
  nicht mehr), `screenOrientation=unspecified` (Quer/Portrait según Drehung).
- **Tool `run_command`**: Mistral Function-Calling — das Modell kann Shell-Kommandos auf dem
  Kali-Laptop (192.168.1.160, User goblin030) **als root via SSH+sudo** ausführen
  (`/etc/sudoers.d/goblin030-nopasswd` = NOPASSWD). SSH-Key: `/app/id_kali` (NAS) →
  authorized_keys auf dem Kali. Direkt testbar via `POST /exec {"command": "..."}`.
- Container-Image: `python:3.12-alpine` + `apk add openssh-client` (Alpine hat kein ssh!).
- **Risiko**: Mit dem Token kann jede Chat-Nachricht beliebige root-Kommandos auf dem Kali
  auslösen. Token nicht weitergeben; Kali-NOPASSWD nur im LAN akzeptabel.

## Grafana-Viewer (2026-12-03)

Grafana 12.3.1 auf dem Kali (192.168.1.160:30000) rendert nicht in der Android-4.2-WebView.
Deshalb: `grafana.html` (ES5, Auto-Refresh 30 s) auf dem Proxy-Container, Daten serverseitig:

- `GET /api/grafana/dashboards` (Token) → Dashboard-Liste via Grafana-API
- `GET /api/grafana/dashboard?uid=...` (Token) → Panels; Werte direkt per Prometheus
  Instant-Query (`http://192.168.1.160:30724/api/v1/query?query=<expr>`, kein Auth nötig)
  — Grafanas eigenes `/api/ds/query` lieferte in v12 leere Ergebnisse, deshalb Prometheus direkt.
- Grafana-Zugriff über Service-Account `kiosk-viewer` (Viewer), Token als
  `/volume1/.grafana-token` (root, 600, ro-gemountet). Token wurde per API erstellt,
  Passwort/Token nie angezeigt (Pipe only).
- **401-Fix**: Statische Seiten (GET /, /grafana.html) sind öffentlich — sonst sieht das
  Tablet keine Token-Eingabemaske. Nur `/api/*`, `/chat`, `/exec` verlangen den Token.
- Launcher `http://192.168.1.150/kiosk.html` hat jetzt 3 Kacheln: Mistral Agent, Grafana, HA.

## Hinweise

- Chat-Seite ist reines ES5 (XHR, kein fetch/ES6) — läuft in der Android-4.2-WebView.
  **Gelernt (2026-12-03):** Nie eine globale Variable `history` nennen — `window.history`
  ist nicht überschreibbar, `history.push()` wirft TypeError, bevor das XHR abgeht
  (Symptom: eigene Nachricht erscheint, Antwort nie). Umbenannt zu `chatLog`.
- DSM-WebStation (Port 80) serviert nur statische Dateien; PHP-Backend war für .php
  defekt (nginx 500) — deshalb eigener Container statt PHP-Proxy.
- Achtung: HA-Lovelace (Port 8123) nutzt modernes JS — in der Android-4.2-WebView
  wird das Dashboard ggf. nicht rendern. Falls ja: HA-"kiosk"-Modus/alte Themes prüfen.

## v3 (2026-12-03): Sparklines statt Text
- Proxy holt pro Panel zusätzlich Prometheus-Range-Query (`/api/v1/query_range`, 1h/15s,
  max 240 Punkte) und liefert `points` im Panel-JSON.
- `grafana.html` zeichnet pro Panel einen Canvas-Sparkline (ES5-Canvas, geht in Android 4.2).
- Werte Anzeige gekürzt (nur Wert bei Einzel-Serie, sonst gekürzte Labels).

## v4 (2026-12-03): Redesign
- Web-Assets liegen versioniert im Repo: `config/kiosk-web/` (kiosk.html, index.html, grafana.html)
- Dark-Theme (#0f1115), Karten mit Radius/Shadow, Chat-Bubbles, -webkit-box-Layout (Android 4.2),
  Canvas-Sparklines mit Farbverlauf, größere Touch-Targets
