// Minimal-EGL per rohem FFI — der klassische Android-Weg (laeuft seit API 9):
// eglGetDisplay(EGL_DEFAULT_DISPLAY) -> eglInitialize -> eglChooseConfig
// (RGBA8888, ES2-renderable) -> WindowSurface -> ES2-Kontext -> MakeCurrent.
// Bewusst ohne glutin: dessen Plattform-Display-Pfad wirft am Xoom
// EGL_BAD_DISPLAY (verifiziert 2026-12-11).
#![allow(non_camel_case_types)]

use std::ffi::c_void;

// EGL-Konstanten (aus eglplatform.h/egl.h)
pub const EGL_SURFACE_TYPE: i32 = 0x3033;
pub const EGL_WINDOW_BIT: i32 = 0x0004;
pub const EGL_RENDERABLE_TYPE: i32 = 0x3040;
pub const EGL_OPENGL_ES2_BIT: i32 = 0x0004;
pub const EGL_RED_SIZE: i32 = 0x3024;
pub const EGL_GREEN_SIZE: i32 = 0x3023;
pub const EGL_BLUE_SIZE: i32 = 0x3022;
pub const EGL_ALPHA_SIZE: i32 = 0x3021;
pub const EGL_NONE: i32 = 0x3038;
pub const EGL_CONTEXT_CLIENT_VERSION: i32 = 0x3098;

#[link(name = "EGL")]
extern "C" {
    fn eglGetDisplay(native_display: *const c_void) -> *mut c_void;
    fn eglInitialize(display: *mut c_void, major: *mut i32, minor: *mut i32) -> u32;
    fn eglChooseConfig(
        display: *mut c_void,
        attrib_list: *const i32,
        configs: *mut *mut c_void,
        config_size: i32,
        num_config: *mut i32,
    ) -> u32;
    fn eglCreateWindowSurface(
        display: *mut c_void,
        config: *mut c_void,
        native_window: *const c_void,
        attrib_list: *const i32,
    ) -> *mut c_void;
    fn eglCreateContext(
        display: *mut c_void,
        config: *mut c_void,
        share_context: *mut c_void,
        attrib_list: *const i32,
    ) -> *mut c_void;
    fn eglMakeCurrent(
        draw: *mut c_void,
        surface: *mut c_void,
        read: *mut c_void,
        context: *mut c_void,
    ) -> u32;
    fn eglSwapBuffers(display: *mut c_void, surface: *mut c_void) -> u32;
    fn eglDestroySurface(display: *mut c_void, surface: *mut c_void) -> u32;
    fn eglDestroyContext(display: *mut c_void, context: *mut c_void) -> u32;
    fn eglGetProcAddress(name: *const u8) -> *const c_void;
    fn eglGetConfigAttrib(display: *mut c_void, config: *mut c_void, attribute: i32, value: *mut i32) -> u32;
}

#[link(name = "android")]
extern "C" {
    // Kanonischer Android-Weg (Google-NDK-Beispiele): das Fenster-Format an
    // das EGL-Config-Format anpassen, sonst kommt es auf alten Treibern zu
    // Format-Mismatch-Stretching (Xoom/Tegra, verifiziert 2026-12-11).
    fn ANativeWindow_setBuffersGeometry(window: *const c_void, width: i32, height: i32, format: i32) -> i32;
}

const EGL_NATIVE_VISUAL_ID: i32 = 0x3140;

#[link(name = "dl")]
extern "C" {
    fn dlopen(filename: *const u8, flag: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const u8) -> *mut c_void;
}

/// Kern-Erkenntnis vom Xoom (2026-12-11): eglGetProcAddress liefert auf
/// Android fuer CORE-Funktionen (glGetString, glViewport, ...) NULL —
/// erlaubt laut EGL-Spec. Die Pointer haengen direkt als Symbole in
/// libGLESv2.so und muessen per dlsym geholt werden. Glow laedt ALLES
/// ueber den Loader → ohne diesen Fallback bleibt glGetString null und
/// der Painter panict ("called glGetString but it was not loaded").
fn gles2_handle() -> *mut c_void {
    use std::sync::OnceLock;
    static HANDLE: OnceLock<usize> = OnceLock::new();
    *HANDLE.get_or_init(|| unsafe {
        // RTLD_NOW = 2
        let name = b"libGLESv2.so\0";
        dlopen(name.as_ptr(), 2) as usize
    }) as *mut c_void
}

/// GL-Funktionspointer: erst eglGetProcAddress, dann dlsym(libGLESv2.so).
pub fn gl_loader(name: &str) -> *const c_void {
    let mut buf = Vec::with_capacity(name.len() + 1);
    buf.extend_from_slice(name.as_bytes());
    buf.push(0);
    unsafe {
        let p = eglGetProcAddress(buf.as_ptr());
        if !p.is_null() {
            return p;
        }
        dlsym(gles2_handle(), buf.as_ptr()) as *const c_void
    }
}

pub struct Egl {
    pub display: *mut c_void,
    pub surface: *mut c_void,
    pub context: *mut c_void,
}

impl Egl {
    /// Initialisiert Display/Surface/Context (ES2) fuer das native Fenster.
    /// `win_w`/`win_h`: aktuelle Fenstergroesse (NativeWindow::width/height).
    /// Der Xoom allokiert den Surface-Buffer bei (0,0)-Geometrie mit der
    /// ROTATIONSLOSEN Breite (hier 800 statt 1280) und der Compositor
    /// streckt ihn dann horizontal (verifiziert 2026-12-11) — deshalb
    /// explizite Buffer-Geometrie beim Config-Wechsel.
    pub fn new(native_window: *const c_void, win_w: i32, win_h: i32) -> Result<Self, String> {
        unsafe {
            let d = eglGetDisplay(std::ptr::null());
            if d.is_null() {
                return Err("eglGetDisplay fehlgeschlagen".into());
            }
            let mut maj = 0i32;
            let mut min = 0i32;
            if eglInitialize(d, &mut maj, &mut min) == 0 {
                return Err(format!("eglInitialize fehlgeschlagen (EGL {maj}.{min})"));
            }

            // 1) RGB888 ohne Alpha — Android-Standard fuer Fenster-Surfaces
            let cfg_888 = [
                EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
                EGL_RENDERABLE_TYPE, EGL_OPENGL_ES2_BIT,
                EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8,
                EGL_NONE,
            ];
            // 2) RGBA8888
            let cfg_8888 = [
                EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
                EGL_RENDERABLE_TYPE, EGL_OPENGL_ES2_BIT,
                EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_ALPHA_SIZE, 8,
                EGL_NONE,
            ];
            // 3) RGB565
            let cfg_565 = [
                EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
                EGL_RENDERABLE_TYPE, EGL_OPENGL_ES2_BIT,
                EGL_RED_SIZE, 5, EGL_GREEN_SIZE, 6, EGL_BLUE_SIZE, 5,
                EGL_NONE,
            ];

            let none = [EGL_NONE];
            let ctx_attrs = [EGL_CONTEXT_CLIENT_VERSION, 2, EGL_NONE];

            for attrs in [&cfg_8888[..], &cfg_888[..], &cfg_565[..]] {
                let mut config: *mut c_void = std::ptr::null_mut();
                let mut n = 0i32;
                if eglChooseConfig(d, attrs.as_ptr(), &mut config, 1, &mut n) == 0 || n < 1 {
                    continue;
                }
                // Config-Format (Android-HAL-Pixelformat) erfragen und das
                // Fenster explizit auf Fenstergroesse+Format umstellen —
                // VOR der Surface-Erstellung. Sonst bleibt der Buffer auf
                // Panel-Groesse (1280x800) und der Compositor spiegelt/
                // croppt willkuerlich (Xoom, verifiziert 2026-12-11).
                let mut visual = -1i32;
                eglGetConfigAttrib(d, config, EGL_NATIVE_VISUAL_ID, &mut visual);
                let fmt = if visual > 0 { visual } else { 0 };
                let rc = ANativeWindow_setBuffersGeometry(native_window, win_w, win_h, fmt);
                if rc != 0 {
                    return Err(format!("setBuffersGeometry rc={rc} (visual={visual})").into());
                }
                let surface = eglCreateWindowSurface(d, config, native_window, none.as_ptr());
                if surface.is_null() {
                    continue;
                }
                let context = eglCreateContext(d, config, std::ptr::null_mut(), ctx_attrs.as_ptr());
                if context.is_null() {
                    eglDestroySurface(d, surface);
                    return Err("eglCreateContext (ES2) fehlgeschlagen".into());
                }
                if eglMakeCurrent(d, surface, surface, context) == 0 {
                    return Err("eglMakeCurrent fehlgeschlagen".into());
                }
                return Ok(Egl {
                    display: d,
                    surface,
                    context,
                });
            }
            Err("keine funktionsfaehige EGL-Konfiguration (ES2)".into())
        }
    }

    pub fn swap(&self) -> bool {
        unsafe { eglSwapBuffers(self.display, self.surface) != 0 }
    }

    /// Tatsaechliche Surface-Groesse (EGL_WIDTH/EGL_HEIGHT) — kann vom
    /// Fenster abweichen (Skalierung durch den Compositor/Treiber).
    pub fn query_size(&self) -> (i32, i32) {
        unsafe { Self::query_surface(self.display, self.surface) }
    }

    unsafe fn query_surface(dpy: *mut c_void, surface: *mut c_void) -> (i32, i32) {
        const EGL_WIDTH: i32 = 0x3055;
        const EGL_HEIGHT: i32 = 0x3056;
        extern "C" {
            fn eglQuerySurface(dpy: *mut c_void, surface: *mut c_void, attribute: i32, value: *mut i32) -> u32;
        }
        let mut w = 0i32;
        let mut h = 0i32;
        unsafe {
            eglQuerySurface(dpy, surface, EGL_WIDTH, &mut w);
            eglQuerySurface(dpy, surface, EGL_HEIGHT, &mut h);
        }
        (w, h)
    }

    /// Kontext/Surface freigeben (bei TerminateWindow). Kontext bleibt
    /// nicht current (eglMakeCurrent(NULL) via Drop).
    pub fn release(&self) {
        unsafe {
            eglMakeCurrent(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            eglDestroySurface(self.display, self.surface);
            eglDestroyContext(self.display, self.context);
        }
    }}
