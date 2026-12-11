// API-17-Kompatibilitaet fuer den Xoom (Android 4.2.2).
// Siehe doku/rust-spike.md: dl_iterate_phdr existiert in bionic erst ab API 21,
// wird aber von Rust 1.82 std/Unwinder hart referenziert — ohne Stub crasht
// der dynamische Loader beim dlopen. Der Stub ruft den Callback nie auf
// (Backtraces bleiben leer), Rueckgabe 0 = "keine Bibliotheken".

#[no_mangle]
pub extern "C" fn dl_iterate_phdr(
    _callback: extern "C" fn(*const u8, usize, *mut u8) -> i32,
    _data: *mut u8,
) -> i32 {
    0
}

// Logcat-Ausgabe direkt aus Rust (liblog.so) — maschinell pruefbar per
// `adb logcat -s GrafanaView`.
mod log_impl {
    use std::ffi::CString;
    use std::os::raw::c_char;
    #[link(name = "log")]
    extern "C" {
        fn __android_log_print(prio: i32, tag: *const c_char, fmt: *const c_char, ...) -> i32;
    }
    pub fn info(tag: &str, msg: &str) {
        let t = CString::new(tag).unwrap();
        let m = CString::new(msg).unwrap();
        unsafe {
            __android_log_print(4, t.as_ptr(), b"%s\0".as_ptr() as *const c_char, m.as_ptr());
        }
    }
}

pub fn log_info(msg: &str) {
    log_impl::info("GrafanaView", msg);
}
