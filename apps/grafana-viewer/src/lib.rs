// Grafana-Viewer v1 — Homelab-Dashboard komplett in Rust auf dem Xoom
// (Android 4.2.2 / API 17, Tegra 2, GLES2).
// Aufbau: android-activity (NativeActivity) + eigenes EGL/GLES2 (mod egl)
// + egui/egui_glow (Shader Es100). Kein WebView und kein eframe/glutin —
// deren EGL-Initialisierung scheitert am 2011er libEGL des Xoom.
#![cfg(target_os = "android")]

mod api17;
mod egl;
mod panels;
mod prom;

use android_activity::input::{InputEvent, MotionAction};
use android_activity::InputStatus;
use android_activity::{AndroidApp, MainEvent, PollEvent};
use egl::Egl;
use egui::{Align, Color32, Layout, Pos2, Rect, Sense, Stroke, Vec2};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use panels::{Fmt, PanelDef};

/// Anzeige-Skalierung: 149-ppi-Display → gross rendern. Konstante statt
/// zoom_factor/native-ppp-State — siehe setup_style und Render-Block.
const ZOOM: f32 = 1.6;

// ---------------------------------------------------------------------------
// Datenmodell + Worker (wie gehabt, reines std)

pub struct PanelState {
    pub title: &'static str,
    pub unit: &'static str,
    pub fmt: Fmt,
    pub accent: Color32,
    pub value: Option<f64>,
    pub history: Vec<f64>,
    pub error: Option<String>,
    pub fetched_secs: u64,
}

impl PanelState {
    fn from_def(d: &PanelDef) -> Self {
        Self {
            title: d.title,
            unit: d.unit,
            fmt: d.fmt,
            accent: d.accent,
            value: None,
            history: Vec::new(),
            error: None,
            fetched_secs: 0,
        }
    }
}

fn worker(tx: Sender<Vec<PanelState>>) {
    let defs = panels::defs();
    loop {
        let mut out = Vec::with_capacity(defs.len());
        for d in &defs {
            let (value, history, error) = fetch_panel(d);
            out.push(PanelState {
                value,
                history,
                error,
                fetched_secs: prom::now_secs(),
                ..PanelState::from_def(d)
            });
        }
        api17::log_info(&format!("Bundle mit {} Panels gesendet", out.len()));
        if tx.send(out).is_err() {
            break;
        }
        std::thread::sleep(Duration::from_secs(30));
    }
}

fn fetch_panel(d: &PanelDef) -> (Option<f64>, Vec<f64>, Option<String>) {
    let value = match prom::query_instant(d.query) {
        Ok(v) => Some(v),
        Err(e) => {
            api17::log_info(&format!("{}: instant fehler: {}", d.title, e));
            None
        }
    };
    let history = match prom::query_range_1h(d.query) {
        Ok(h) => h,
        Err(e) => {
            api17::log_info(&format!("{}: range fehler: {}", d.title, e));
            Vec::new()
        }
    };
    let error = if value.is_none() {
        Some("keine Daten".to_string())
    } else {
        None
    };
    (value, history, error)
}

// ---------------------------------------------------------------------------
// UI-Inhalt (egui, ohne eframe: eigene Loop ruft ui() je Frame)

struct Viewer {
    rx: Receiver<Vec<PanelState>>,
    states: Vec<PanelState>,
}

impl Viewer {
    fn ui(&mut self, ctx: &egui::Context) {
        while let Ok(s) = self.rx.try_recv() {
            self.states = s;
        }

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Homelab Monitor")
                        .size(28.0)
                        .strong()
                        .color(Color32::from_rgb(232, 234, 237)),
                );
                ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                    let ok = self.states.iter().filter(|p| p.value.is_some()).count();
                    let age = self
                        .states
                        .iter()
                        .filter(|p| p.fetched_secs > 0)
                        .map(|p| p.fetched_secs)
                        .max()
                        .map(|t| prom::now_secs().saturating_sub(t))
                        .unwrap_or(0);
                    ui.label(
                        egui::RichText::new(format!(
                            "{ok}/{} Panels · vor {age} s",
                            self.states.len()
                        ))
                        .size(17.0)
                        .color(Color32::from_rgb(154, 160, 166)),
                    );
                });
            });
            ui.add_space(6.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Grid::new("panels")
                        .num_columns(2)
                        .spacing([14.0, 14.0])
                        .min_col_width(340.0)
                        .show(ui, |ui| {
                            for chunk in self.states.chunks(2) {
                                for p in chunk {
                                    card(ui, p);
                                }
                                ui.end_row();
                            }
                        });
                });
        });
    }
}

fn card(ui: &mut egui::Ui, p: &PanelState) {
    // WICHTIG (Xoom/Tegra 2): egui::Frame triggert hier eine massive
    // X-Streckung von Fill UND Inhalt (Bisect 2026-12-11: Grid/Scroll/
    // Rounding/Feather sind es nicht — Frame weg, Alles korrekt).
    // Ersatz: explizites allocate + painter-Rect + child_ui.
    let has_spark = p.fmt != Fmt::Bool && p.history.len() > 1;
    let h = if has_spark { 158.0 } else { 96.0 };
    let (rect, _) = ui.allocate_exact_size(Vec2::new(372.0, h), Sense::hover());
    ui.painter()
        .rect_filled(rect, 12.0, Color32::from_rgb(26, 29, 36));
    let mut cu = ui.child_ui(
        rect.shrink(16.0),
        egui::Layout::top_down(egui::Align::LEFT),
        None,
    );
    cu.label(
        egui::RichText::new(p.title)
            .size(19.0)
            .color(Color32::from_rgb(200, 204, 212)),
    );
    cu.add_space(4.0);

    match (p.fmt, p.value) {
        (Fmt::Bool, Some(v)) => {
            let (txt, col) = if v >= 0.5 {
                ("AN", Color32::from_rgb(52, 168, 83))
            } else {
                ("AUS", Color32::from_rgb(234, 67, 53))
            };
            cu.label(egui::RichText::new(txt).size(40.0).strong().color(col));
        }
        (_, Some(v)) => {
            let num = match p.fmt {
                Fmt::Percent | Fmt::Celsius | Fmt::Mbit => format!("{v:.1}"),
                Fmt::Ms | Fmt::Count => format!("{v:.0}"),
                Fmt::Bool => format!("{v}"),
            };
            cu.horizontal(|cu| {
                cu.label(
                    egui::RichText::new(num)
                        .size(40.0)
                        .strong()
                        .color(p.accent),
                );
                if !p.unit.is_empty() {
                    cu.label(
                        egui::RichText::new(p.unit)
                            .size(18.0)
                            .color(Color32::from_rgb(154, 160, 166)),
                    );
                }
            });
        }
        (_, None) => {
            cu.label(
                egui::RichText::new("—")
                    .size(40.0)
                    .color(Color32::from_rgb(90, 96, 104)),
            );
        }
    }

    if has_spark {
        cu.add_space(2.0);
        // Feste Breite! available_width() waere hier die Restbreite und
        // blaeht die Karte auf — Xoom verifiziert 2026-12-11.
        let (srect, _) = cu.allocate_exact_size(Vec2::new(306.0, 44.0), Sense::hover());
        let pts = sparkline_points(&p.history, srect);
        cu.painter().line(pts, Stroke::new(2.0, p.accent));
    }

    cu.add_space(2.0);
    let footer = match &p.error {
        Some(e) => egui::RichText::new(e).size(14.0).color(Color32::from_rgb(234, 67, 53)),
        None => egui::RichText::new("OK").size(14.0).color(Color32::from_rgb(110, 116, 124)),
    };
    cu.label(footer);
}

fn sparkline_points(hist: &[f64], rect: Rect) -> Vec<Pos2> {
    let min = hist.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = hist.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let span = (max - min).max(1e-9);
    let pad = 3.0;
    let w = rect.width() - 2.0 * pad;
    let h = rect.height() - 2.0 * pad;
    let n = hist.len() as f32;
    hist.iter()
        .enumerate()
        .map(|(i, v)| {
            let x = rect.left() + pad + w * (i as f32 / n as f32);
            let y = rect.bottom() - pad - h * ((v - min) as f32 / span as f32);
            Pos2::new(x, y)
        })
        .collect()
}

fn setup_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = Color32::from_rgb(15, 17, 21);
    style.visuals.widgets.noninteractive.fg_stroke =
        Stroke::new(1.0, Color32::from_rgb(154, 160, 166));
    ctx.set_style(style);
    // KEIN set_zoom_factor: egui 0.30 ueberschreibt beim ersten Frame nach
    // zoom-Aenderung den screen_rect mit dem skalierten ALT-Wert (10000/1.6
    // = 6250x6250 → vollbreite Karten, am Xoom verifiziert). Stattdessen
    // kommt die Skalierung deterministisch ueber native_pixels_per_point
    // in der Viewport-Info JEDES Frames (siehe Render-Block) — ppp konstant.
}

// ---------------------------------------------------------------------------
// Einstiegspunkt + eigene Event-/Render-Loop

#[no_mangle]
fn android_main(app: AndroidApp) {
    api17::log_info("GrafanaView: android_main (eigene EGL-Glue, kein eframe)");

    let (tx, rx) = mpsc::channel::<Vec<PanelState>>();
    std::thread::spawn(move || worker(tx));

    let egui_ctx = egui::Context::default();
    setup_style(&egui_ctx);
    let mut viewer = Viewer {
        rx,
        states: panels::defs().iter().map(PanelState::from_def).collect(),
    };

    let mut gl: Option<Arc<glow::Context>> = None;
    let mut painter: Option<egui_glow::Painter> = None;
    let mut egl_state: Option<Egl> = None;
    let mut pending: Vec<egui::Event> = Vec::new();
    let mut dirty = true;
    let mut last_draw = 0u64;

    loop {
        app.poll_events(Some(Duration::from_millis(50)), |event| match event {
            PollEvent::Main(MainEvent::InitWindow { .. })
            | PollEvent::Main(MainEvent::WindowResized { .. })
            | PollEvent::Main(MainEvent::RedrawNeeded { .. })
            | PollEvent::Main(MainEvent::Resume { .. }) => {
                dirty = true;
            }
            PollEvent::Main(MainEvent::TerminateWindow { .. }) => {
                painter = None;
                if let Some(e) = egl_state.take() {
                    e.release();
                }
                gl = None;
            }
            _ => {}
        });

        // Eingaben abholen (Touch -> egui-Pointer-Events); die Iterator-API
        // ist callback-basiert: iter.next(|event| ...) bis false.
        if let Ok(mut iter) = app.input_events_iter() {
            loop {
                let more = iter.next(|event| {
                    match event {
                        InputEvent::MotionEvent(motion) => {
                            let ppp = ZOOM;
                            let ptr = motion.pointer_at_index(0);
                            let pos = Pos2::new(ptr.x() / ppp, ptr.y() / ppp);
                            match motion.action() {
                                MotionAction::Down => {
                                    pending.push(egui::Event::PointerButton {
                                        pos,
                                        button: egui::PointerButton::Primary,
                                        pressed: true,
                                        modifiers: egui::Modifiers::default(),
                                    });
                                    dirty = true;
                                }
                                MotionAction::Move => {
                                    pending.push(egui::Event::PointerMoved(pos));
                                    dirty = true;
                                }
                                MotionAction::Up | MotionAction::Cancel => {
                                    pending.push(egui::Event::PointerButton {
                                        pos,
                                        button: egui::PointerButton::Primary,
                                        pressed: false,
                                        modifiers: egui::Modifiers::default(),
                                    });
                                    dirty = true;
                                }
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                    InputStatus::Handled
                });
                if !more {
                    break;
                }
            }
        }

        // Fenster + EGL/Glow/Painter initialisieren, sobald Fenster da ist
        if egl_state.is_none() {
            if let Some(win) = app.native_window() {
                let ptr = win.ptr().as_ptr() as *const _;
                match Egl::new(ptr, win.width(), win.height()) {
                    Ok(e) => {
                        let (sw, sh) = e.query_size();
                        api17::log_info(&format!(
                            "EGL-Surface {sw}x{sh} vs Fenster {}x{}",
                            win.width(),
                            win.height()
                        ));
                        let ctx = unsafe {
                            glow::Context::from_loader_function(|name| egl::gl_loader(name))
                        };
                        let ctx = Arc::new(ctx);
                        match egui_glow::Painter::new(
                            ctx.clone(),
                            "",
                            Some(egui_glow::ShaderVersion::Es100),
                            false,
                        ) {
                            Ok(p) => {
                                api17::log_info(&format!(
                                    "EGL+GLES2 da, Fenster {}x{}",
                                    win.width(),
                                    win.height()
                                ));
                                egl_state = Some(e);
                                gl = Some(ctx);
                                painter = Some(p);
                                dirty = true;
                            }
                            Err(err) => {
                                api17::log_info(&format!("Painter::new fehler: {err}"));
                            }
                        }
                    }
                    Err(e) => {
                        api17::log_info(&format!("EGL-Fehler: {e}"));
                    }
                }
            }
        }

        // Rendern: bei Aenderungen, Eingaben oder mind. 1x pro Sekunde
        let now = prom::now_secs();
        if painter.is_some() && egl_state.is_some() {
            if dirty || now.saturating_sub(last_draw) >= 1 {
                let Some(egl_ref) = egl_state.as_ref() else { continue };
                let Some(painter_ref) = painter.as_mut() else { continue };
                if let Some(win) = app.native_window() {
                    let (w, h) = (win.width().max(1) as u32, win.height().max(1) as u32);
                    let ppp = ZOOM;
                    let screen_rect = Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(w as f32 / ppp, h as f32 / ppp),
                    );
                    let mut raw = egui::RawInput::default();
                    raw.screen_rect = Some(screen_rect);
                    // Skalierung ueber native_pixels_per_point JEDES Frame:
                    // zoom_factor bleibt 1.0 → kein set_zoom_factor-Hack mit
                    // seinem screen_rect-Override im ersten Frame.
                    let mut vi = egui::ViewportInfo::default();
                    vi.native_pixels_per_point = Some(ppp);
                    vi.inner_rect = Some(screen_rect);
                    vi.outer_rect = Some(screen_rect);
                    raw.viewports.insert(egui::ViewportId::ROOT, vi);
                    raw.time = Some(now as f64);
                    raw.events = std::mem::take(&mut pending);

                    let full = egui_ctx.run(raw, |ctx| viewer.ui(ctx));
                    let ppp = egui_ctx.pixels_per_point();
                    let mut clipped = egui_ctx.tessellate(full.shapes, ppp);
                    // Xoom/Tegra-Workaround: der Compositor präsentiert den
                    // Buffer vertikal gespiegelt (per Eichmessung bestimmt:
                    // screen_y = C - y). Wir spiegeln die Meshes + Clip-Rects
                    // vorher — Glyphen bleiben lesbar, UVs wandern mit ihren
                    // Vertices nicht. Dokumentiert in doku/grafana-viewer.md.
                    let h_pt = screen_rect.height();
                    for cp in clipped.iter_mut() {
                        let r = cp.clip_rect;
                        cp.clip_rect = egui::Rect {
                            min: egui::Pos2::new(r.min.x, h_pt - r.max.y),
                            max: egui::Pos2::new(r.max.x, h_pt - r.min.y),
                        };
                        if let egui::epaint::Primitive::Mesh(mesh) = &mut cp.primitive {
                            for v in mesh.vertices.iter_mut() {
                                v.pos.y = h_pt - v.pos.y;
                            }
                        }
                    }
                    painter_ref.paint_and_update_textures(
                        [w, h],
                        ppp,
                        &clipped,
                        &full.textures_delta,
                    );
                    egl_ref.swap();
                    last_draw = now;
                    dirty = false;
                }
            }
        }
    }
}
