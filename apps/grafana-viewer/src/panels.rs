// Panel-Definitionen des Homelab-Dashboards (v1).
// PromQL-Ausdruecke gegen Prometheus auf kali-server :30724
// (NAS node_exporter .150:9100, kali node_exporter .160:9100,
// FRITZ!Box- und tv-monitor-Exporter).
// Queries am 2026-12-11 gegen die echte API verifiziert (NAS CPU/RAM/Disk OK).

use egui::Color32;

#[derive(Clone, Copy, PartialEq)]
pub enum Fmt {
    Percent,
    Celsius,
    Mbit,
    Ms,
    Count,
    Bool,
}

pub struct PanelDef {
    pub title: &'static str,
    pub unit: &'static str,
    pub query: &'static str,
    pub fmt: Fmt,
    pub accent: Color32,
}

pub fn defs() -> Vec<PanelDef> {
    vec![
        PanelDef {
            title: "NAS CPU",
            unit: "%",
            query: "100 - (avg by (instance) (rate(node_cpu_seconds_total{instance=\"192.168.1.150:9100\",mode=\"idle\"}[5m])) * 100)",
            fmt: Fmt::Percent,
            accent: Color32::from_rgb(79, 140, 255),
        },
        PanelDef {
            title: "NAS RAM",
            unit: "%",
            query: "100 - (node_memory_MemAvailable_bytes{instance=\"192.168.1.150:9100\"}/node_memory_MemTotal_bytes{instance=\"192.168.1.150:9100\"})*100",
            fmt: Fmt::Percent,
            accent: Color32::from_rgb(79, 140, 255),
        },
        PanelDef {
            title: "NAS Disk /volume1",
            unit: "%",
            query: "100 - (node_filesystem_avail_bytes{instance=\"192.168.1.150:9100\",mountpoint=\"/volume1\"}/node_filesystem_size_bytes{instance=\"192.168.1.150:9100\",mountpoint=\"/volume1\"})*100",
            fmt: Fmt::Percent,
            accent: Color32::from_rgb(79, 140, 255),
        },
        PanelDef {
            title: "NAS Platten-Temp (max)",
            unit: "°C",
            query: "max(nas_disk_temp_celsius{instance=\"192.168.1.150:9100\"})",
            fmt: Fmt::Celsius,
            accent: Color32::from_rgb(251, 188, 4),
        },
        PanelDef {
            title: "kali-server CPU",
            unit: "%",
            query: "100 - (avg by (instance) (rate(node_cpu_seconds_total{instance=\"192.168.1.160:9100\",mode=\"idle\"}[5m])) * 100)",
            fmt: Fmt::Percent,
            accent: Color32::from_rgb(171, 124, 255),
        },
        PanelDef {
            title: "WAN Down (FB)",
            unit: "Mbit/s",
            query: "rate(fritz_wan_bytes_received_total[5m])*8/1000000",
            fmt: Fmt::Mbit,
            accent: Color32::from_rgb(52, 168, 83),
        },
        PanelDef {
            title: "WAN Up (FB)",
            unit: "Mbit/s",
            query: "rate(fritz_wan_bytes_sent_total[5m])*8/1000000",
            fmt: Fmt::Mbit,
            accent: Color32::from_rgb(52, 168, 83),
        },
        PanelDef {
            title: "Aktive Hosts (FB)",
            unit: "",
            query: "fritz_hosts_active",
            fmt: Fmt::Count,
            accent: Color32::from_rgb(138, 180, 212),
        },
        PanelDef {
            title: "AppleTV .152 online",
            unit: "",
            query: "tv_up",
            fmt: Fmt::Bool,
            accent: Color32::from_rgb(52, 168, 83),
        },
        PanelDef {
            title: "AppleTV Ping",
            unit: "ms",
            query: "tv_ping_latency_ms",
            fmt: Fmt::Ms,
            accent: Color32::from_rgb(138, 180, 212),
        },
    ]
}
