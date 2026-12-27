// Batch cull predicate, same rule as the Java arm in Bench.java.
// Plain C ABI, called from Java 22 FFM (no JNI glue), pointers into native memory.
#[no_mangle]
pub extern "C" fn cull_batch(
    d: *const f64,
    s: *const f64,
    c: *const f64,
    out: *mut u8,
    n: usize,
    max_d: f64,
    speed_thr: f64,
    cos_thr: f64,
) {
    unsafe {
        let d = std::slice::from_raw_parts(d, n);
        let s = std::slice::from_raw_parts(s, n);
        let c = std::slice::from_raw_parts(c, n);
        let out = std::slice::from_raw_parts_mut(out, n);
        for i in 0..n {
            out[i] = (d[i] > max_d && s[i] < speed_thr && c[i] < cos_thr) as u8;
        }
    }
}
