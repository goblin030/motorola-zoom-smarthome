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

## Hinweise

- Chat-Seite ist reines ES5 (XHR, kein fetch/ES6) — läuft in der Android-4.2-WebView.
  **Gelernt (2026-12-03):** Nie eine globale Variable `history` nennen — `window.history`
  ist nicht überschreibbar, `history.push()` wirft TypeError, bevor das XHR abgeht
  (Symptom: eigene Nachricht erscheint, Antwort nie). Umbenannt zu `chatLog`.
- DSM-WebStation (Port 80) serviert nur statische Dateien; PHP-Backend war für .php
  defekt (nginx 500) — deshalb eigener Container statt PHP-Proxy.
- Achtung: HA-Lovelace (Port 8123) nutzt modernes JS — in der Android-4.2-WebView
  wird das Dashboard ggf. nicht rendern. Falls ja: HA-"kiosk"-Modus/alte Themes prüfen.
