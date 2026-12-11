// Spike: laeuft Rust 1.82 std auf Android 4.2.2 (API 17, Motorola Xoom/CM10.1)?
// JNI-Hello-World, das gezielt std-Teile testet, die auf altem bionic kritisch sind:
// Threads + mpsc (pthreads/futex), SystemTime (clock_gettime), Heap (Vec/format!).
use jni::objects::JClass;
use jni::sys::jstring;
use jni::JNIEnv;

// Logcat-Ausgabe direkt aus Rust (liblog.so, im NDK-Sysroot): macht den Test
// maschinell nachweisbar — `adb logcat -s RustSpike` zeigt die Zeile vom Geraet.
mod android_log {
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
            __android_log_print(3, t.as_ptr(), b"%s\0".as_ptr() as *const c_char, m.as_ptr());
        }
    }
}

fn build_report() -> String {
    android_log::info("RustSpike", "starte std-Checks (Thread/mpsc, clock_gettime, Heap)");
    // pthread/futex-Test: Worker-Thread rechnet und schickt Ergebnis zurueck.
    let (tx, rx) = std::sync::mpsc::channel::<u64>();
    std::thread::spawn(move || {
        let mut acc: u64 = 0;
        for i in 0..250_000u64 {
            acc = acc.wrapping_add(i.wrapping_mul(3));
        }
        tx.send(acc).expect("mpsc send");
    });
    let acc = rx.recv().expect("mpsc recv");

    // clock_gettime-Test (clock_gettime gibt es erst ab API 17).
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("SystemTime")
        .as_secs();

    // Heap/Formatter-Test.
    let heap: Vec<String> = (0..64).map(|i| format!("z{}", i)).collect();

    let msg = format!(
        "Rust std laeuft auf Android 4.2.2 (API 17)!\n\n\
         rustc 1.82.0 (gepinnt, Compat-Hacks vor API-21-Reduktion)\n\n\
         std-Checks:\n- Thread + mpsc: acc = {}\n- clock_gettime: {} s seit Epoch\n- Heap: Vec mit {} Eintraegen",
        acc,
        secs,
        heap.len()
    );
    android_log::info("RustSpike", &msg);
    msg
}

#[no_mangle]
pub extern "system" fn Java_homelab_rustspike_SpikeActivity_rustSpoke<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    let msg = build_report();
    match env.new_string(msg) {
        Ok(s) => s.as_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

// --- API-21-Kompatibilitaet -------------------------------------------------
// dl_iterate_phdr fehlt in bionic vor Android 5 (API 21); std/Unwinder von
// Rust 1.82 referenzieren es trotzdem hart (Loader-Fehler auf dem Xoom
// verifiziert 2026-12-11). Stub: Callback wird nie aufgerufen → Backtraces
// leer, dlopen laeuft. Rueckgabewert 0 = "keine Bibliotheken durchlaufen".
#[no_mangle]
pub extern "C" fn dl_iterate_phdr(
    _callback: extern "C" fn(*const u8, usize, *mut u8) -> i32,
    _data: *mut u8,
) -> i32 {
    0
}
