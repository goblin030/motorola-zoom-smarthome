// Minimaler Prometheus-Client: std-only (TcpStream, HTTP/1.0 — dadurch keine
// Chunked-Encoding-Notwendigkeit), kein TLS noetig (Prometheus :30724 im LAN
// offen). Instant-Query + Range-Query (1 h, 15 s Step — wie grafana.html).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const HOST: &str = "192.168.1.160:30724";
const TIMEOUT: Duration = Duration::from_secs(5);

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn http_get(path: &str) -> Result<String, String> {
    let mut stream = TcpStream::connect(HOST).map_err(|e| format!("connect: {e}"))?;
    stream
        .set_read_timeout(Some(TIMEOUT))
        .or(Err("read-timeout"))?;
    stream
        .set_write_timeout(Some(TIMEOUT))
        .or(Err("write-timeout"))?;
    let req = format!(
        "GET {path} HTTP/1.0\r\nHost: {HOST}\r\nUser-Agent: xoom-grafana/1\r\n\r\n"
    );
    stream.write_all(req.as_bytes()).map_err(|e| format!("write: {e}"))?;
    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).map_err(|e| format!("read: {e}"))?;
    let txt = String::from_utf8_lossy(&buf);
    match txt.find("\r\n\r\n") {
        Some(i) => {
            let body = &txt[i + 4..];
            if body.starts_with("0\r\n") {
                // HTTP/1.0 sollte nicht chunken, aber sicher ist sicher:
                return Err("chunked-Antwort unerwartet".to_string());
            }
            Ok(body.to_string())
        }
        None => Err("kein HTTP-Body".to_string()),
    }
}

/// Instant-Query: erster Zeitreihenwert als f64.
pub fn query_instant(expr: &str) -> Result<f64, String> {
    let path = format!("/api/v1/query?query={}", urlencode(expr));
    let body = http_get(&path)?;
    let v: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("json: {e}"))?;
    if v["status"] != "success" {
        return Err(format!("prom: {}", v["error"].as_str().unwrap_or("?")));
    }
    let arr = v["data"]["result"]
        .as_array()
        .ok_or("keine Daten (leer)")?;
    if arr.is_empty() {
        return Err("keine Daten".to_string());
    }
    let s = arr[0]["value"][1]
        .as_str()
        .ok_or("Wert kein String")?
        .parse::<f64>()
        .map_err(|e| format!("parse: {e}"))?;
    Ok(s)
}

/// Range-Query ueber die letzte Stunde, 15-s-Step → Serie fuer Sparkline.
pub fn query_range_1h(expr: &str) -> Result<Vec<f64>, String> {
    let end = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    let start = end - 3600;
    let path = format!(
        "/api/v1/query_range?query={}&start={start}&end={end}&step=15",
        urlencode(expr)
    );
    let body = http_get(&path)?;
    let v: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("json: {e}"))?;
    if v["status"] != "success" {
        return Err(format!("prom: {}", v["error"].as_str().unwrap_or("?")));
    }
    let arr = v["data"]["result"]
        .as_array()
        .ok_or("keine Daten (leer)")?;
    if arr.is_empty() {
        return Err("keine Daten".to_string());
    }
    let values = arr[0]["values"]
        .as_array()
        .ok_or("keine Werte")?;
    let mut out = Vec::with_capacity(values.len());
    for pair in values {
        if let Some(s) = pair[1].as_str() {
            if let Ok(f) = s.parse::<f64>() {
                out.push(f);
            }
        }
    }
    Ok(out)
}

/// Sekunden seit Epoch (fuer "vor N s"-Anzeige ohne Zeitzonen-Geraffel).
pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
