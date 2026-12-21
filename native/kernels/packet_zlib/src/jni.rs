//! JNI surface for the compression kernel.
//!
//! # Why this one differs from every other kernel's JNI
//!
//! The other kernels take `byte[]` and `long[]` and write decisions into them.
//! That is fine for 200 bytes of AFK decisions, and it is wrong for this one:
//! a packet is kilobytes, and `GetByteArrayElements` on a kilobyte array may
//! copy it -- which would allocate exactly the garbage this kernel exists to
//! avoid. The copying is invisible; it just shows up later as a collector that
//! still runs.
//!
//! So this kernel takes **direct `ByteBuffer`s**. `NewDirectByteBuffer` memory
//! is not managed by the JVM, is never moved, and can be read and written
//! through `GetDirectBufferAddress` with no copy in either direction. The Java
//! side allocates one direct buffer per connection and reuses it forever, which
//! is the same lifetime a netty `ByteBuf` already has.
//!
//! # The buffer contract
//!
//! `input` is read from its start for `input_len` bytes. `output` is written
//! from its start, and must have room for `bound(input_len)` when compressing.
//! Nothing is appended to either buffer and neither position is touched: the
//! caller manages its own bookkeeping, because a JNI function that moves a
//! `ByteBuffer`'s position is a function that has to be trusted by every
//! caller, and trusting it is unnecessary when returning the length is enough.
//!
//! # Refusal is negative
//!
//! Input is not modified. A failed compression may have written a partial
//! stream to the output, so callers must discard it before falling back. Do not
//! expose output to the network until a non-negative result is returned.

use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::{bound, deflate_cached, inflate, Inflated};

#[path = "../../../jni_common.rs"]
mod jni_common;

use self::jni_common::{JniEnv, JObject};

/// Returned when a buffer handle is null or its address cannot be read.
pub const ERR_BAD_BUFFER: i32 = -5;
/// Returned when a length is negative or larger than the buffer it names.
pub const ERR_LEN: i32 = -6;
/// Returned when the kernel panicked. The JVM must fall back to the JDK.
pub const ERR_PANIC: i32 = -4;

static FIRST_CALL: jni_common::OnceLog = jni_common::OnceLog::new();

/// Reads `env->GetDirectBufferAddress(buffer)` and its capacity.
///
/// # Safety
/// `env` must be the JNI environment the JVM passed in, and `buffer` a handle
/// to a `java.nio.ByteBuffer` or null.
unsafe fn direct(env: JniEnv, buffer: JObject) -> Option<(*mut u8, usize)> {
    if buffer.is_null() { return None; }
    let addr = jni_common::direct_buffer_address(env, buffer) as *mut u8;
    let cap = jni_common::direct_buffer_capacity(env, buffer);
    if addr.is_null() || cap < 0 || cap as u64 > isize::MAX as u64 { return None; }
    Some((addr, cap as usize))
}

// Check *ranges* before creating Rust references: distinct direct-buffer views
// can overlap even when their starting addresses differ. Overflow fails closed.
fn disjoint(a: usize, a_len: usize, b: usize, b_len: usize) -> bool {
    match (a.checked_add(a_len), b.checked_add(b_len)) {
        (Some(a_end), Some(b_end)) => a_len == 0 || b_len == 0 || a_end <= b || b_end <= a,
        _ => false,
    }
}

/// FFI: compress `input_len` bytes of `input` into `output`.
///
/// Returns the number of bytes written, or a negative code meaning "fall back
/// to the JDK's Deflater".
///
/// # Safety
/// Called by the JVM. Both buffers must be direct, distinct, and must not be
/// mutated by another thread for the duration of the call. `input_len` must be
/// within `input`'s capacity.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_packetDeflate"]
pub unsafe extern "C" fn ohi_packet_deflate(
    env: JniEnv,
    _clazz: JObject,
    input: JObject,
    input_len: i32,
    output: JObject,
) -> i32 {
    if input_len < 0 {
        return ERR_LEN;
    }
    let input_len = input_len as usize;

    let (in_ptr, in_cap) = match direct(env, input) {
        Some(v) => v,
        None => return ERR_BAD_BUFFER,
    };
    let (out_ptr, out_cap) = match direct(env, output) {
        Some(v) => v,
        None => return ERR_BAD_BUFFER,
    };
    if input_len > in_cap {
        return ERR_LEN;
    }
    if !disjoint(in_ptr as usize, input_len, out_ptr as usize, out_cap) {
        return ERR_BAD_BUFFER;
    }
    // bound() is what the caller must have sized for; if it did not, refusing
    // here is cheaper than discovering a truncated stream later.
    if out_cap < bound(input_len) {
        return crate::code_out_too_small();
    }

    let in_slice = std::slice::from_raw_parts(in_ptr, input_len);
    let out_slice = std::slice::from_raw_parts_mut(out_ptr, out_cap);
    let rc = catch_unwind(AssertUnwindSafe(|| {
        // deflate_cached, not deflate: a body already compressed for another
        // connection this tick returns those bytes instead of paying for a
        // second compress. Same length, same bytes, same refusal contract —
        // the caller cannot tell, which is the whole design (SharedFrames,
        // horizon server-next.md §5, harvested and reimplemented MIT).
        deflate_cached(in_slice, out_slice).map_or(crate::code_out_too_small(), |n| n as i32)
    }))
    .unwrap_or(ERR_PANIC);

    if rc >= 0
        && FIRST_CALL.log(
            "packet_zlib",
            "kernel apelat: compresie pachete in Rust, zero obiecte alocate",
        )
    {
        jni_common::log_int("packet_zlib", rc as usize);
    }
    rc
}

/// FFI: decompress the zlib stream at the start of `input` into `output`.
///
/// Returns the decompressed length, or a negative code. `ERR_INFLATE_BAD` means
/// the bytes are not a zlib stream this kernel can read, and the caller must
/// leave the error to the JDK so the message stays vanilla's.
///
/// # Safety
/// Same as [`ohi_packet_deflate`].
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_packetInflate"]
pub unsafe extern "C" fn ohi_packet_inflate(
    env: JniEnv,
    _clazz: JObject,
    input: JObject,
    input_len: i32,
    output: JObject,
    output_len: i32,
) -> i32 {
    if input_len < 0 || output_len < 0 {
        return ERR_LEN;
    }
    let (input_len, output_len) = (input_len as usize, output_len as usize);

    let (in_ptr, in_cap) = match direct(env, input) {
        Some(v) => v,
        None => return ERR_BAD_BUFFER,
    };
    let (out_ptr, out_cap) = match direct(env, output) {
        Some(v) => v,
        None => return ERR_BAD_BUFFER,
    };
    if input_len > in_cap || output_len > out_cap {
        return ERR_LEN;
    }
    if !disjoint(in_ptr as usize, input_len, out_ptr as usize, output_len) {
        return ERR_BAD_BUFFER;
    }
    let in_slice = std::slice::from_raw_parts(in_ptr, input_len);
    let out_slice = std::slice::from_raw_parts_mut(out_ptr, output_len);
    let rc = catch_unwind(AssertUnwindSafe(|| {
        match inflate(in_slice, out_slice) {
            Inflated::Done(n) => n as i32,
            // Full means "ask again with more room"; -2 is that answer, and it
            // is distinct from Bad on purpose.
            Inflated::Full => crate::code_out_too_small(),
            Inflated::Bad => crate::code_inflate_bad(),
        }
    }))
    .unwrap_or(ERR_PANIC);

    if rc >= 0
        && FIRST_CALL.log(
            "packet_zlib",
            "kernel apelat: decomprimare pachete in Rust, zero obiecte alocate",
        )
    {
        jni_common::log_int("packet_zlib", rc as usize);
    }
    rc
}

/// FFI: the output size the caller must reserve for `input_len` input bytes.
///
/// Exported so the Java side never hardcodes zlib's formula. It takes no
/// buffers, so it is safe to call before any library state exists -- which is
/// exactly when a connection is being set up.
#[export_name = "Java_ro_oxihybrid_core_NativeLibrary_packetBound"]
pub extern "C" fn ohi_packet_bound(input_len: i32) -> i32 {
    if input_len < 0 {
        return ERR_LEN;
    }
    // GUARDED LIKE EVERY ENTRY POINT: `bound` is integer arithmetic today, but
    // overflow-checks make a bad future formula a panic, and a panic here
    // aborts the JVM instead of handing the caller a negative code.
    catch_unwind(AssertUnwindSafe(|| {
        let b = bound(input_len as usize);
        // 2 GB is the protocol's own limit; a bound larger than i32::MAX is a
        // number the caller cannot use as a buffer size anyway.
        if b > i32::MAX as usize {
            ERR_LEN
        } else {
            b as i32
        }
    }))
    .unwrap_or(ERR_PANIC)
}

/// Standalone experimental Forge bridge, same contract as NativeLibrary.
///
/// # Safety
/// `env` and both object handles must be valid for this JVM call, and both
/// objects must be live direct `ByteBuffer`s. Their memory ranges must not
/// overlap or be accessed concurrently; `input_len` must fit the input buffer,
/// and the output buffer must have room for `bound(input_len)`. The JNI handles
/// and direct-buffer storage must remain valid for the duration of the call.
#[export_name = "Java_ro_oxihybrid_rustnet_NativeCodec_deflate"]
pub unsafe extern "C" fn rustnet_deflate(
    env: JniEnv, clazz: JObject, input: JObject, input_len: i32, output: JObject,
) -> i32 {
    ohi_packet_deflate(env, clazz, input, input_len, output)
}

#[cfg(test)]
mod alias_tests {
    use super::disjoint;
    #[test]
    fn rejects_partially_overlapping_views_and_overflow() {
        assert!(!disjoint(100, 20, 110, 20));
        assert!(!disjoint(110, 20, 100, 20));
        assert!(!disjoint(100, 20, 100, 20));
        assert!(disjoint(100, 20, 120, 20));
        assert!(disjoint(100, 0, 100, 20));
        assert!(!disjoint(usize::MAX - 1, 4, 10, 1));
    }
}

/// Experimental chunk-packet long-array conversion: the input contains native-
/// endian 64-bit words in a direct buffer; output is network big-endian bytes.
/// Nothing is written to a Minecraft packet until the Java caller sees success.
///
/// # Safety
/// Both objects must be live direct byte buffers. The caller must not mutate or
/// alias either region while this function is running.
#[export_name = "Java_ro_oxihybrid_rustchunk_NativeWords_swap"]
pub unsafe extern "C" fn rustchunk_swap(
    env: JniEnv, _clazz: JObject, input: JObject, output: JObject, count: i32,
) -> i32 {
    if count < 0 { return ERR_LEN; }
    let bytes = match (count as usize).checked_mul(8) {
        Some(v) if v <= i32::MAX as usize => v,
        _ => return ERR_LEN,
    };
    let (src, src_cap) = match direct(env, input) { Some(v) => v, None => return ERR_BAD_BUFFER };
    let (dst, dst_cap) = match direct(env, output) { Some(v) => v, None => return ERR_BAD_BUFFER };
    if src_cap < bytes || dst_cap < bytes { return ERR_LEN; }
    if !disjoint(src as usize, bytes, dst as usize, bytes) { return ERR_BAD_BUFFER; }
    catch_unwind(AssertUnwindSafe(|| {
        let source = std::slice::from_raw_parts(src, bytes);
        let target = std::slice::from_raw_parts_mut(dst, bytes);
        for (s, d) in source.as_chunks::<8>().0.iter().zip(target.as_chunks_mut::<8>().0.iter_mut()) {
            let mut word = [0u8; 8];
            word.copy_from_slice(s);
            d.copy_from_slice(&u64::from_ne_bytes(word).to_be_bytes());
        }
        bytes as i32
    })).unwrap_or(ERR_PANIC)
}

/// Read a Java long array in one short JNI critical section and encode into a
/// separate direct scratch buffer. The caller must not mutate the array or the
/// destination concurrently. No JNI calls or allocation occur while pinned.
///
/// # Safety
/// `env` and both handles must be from the active Java native call; `array`
/// must be a long[] and `output` a writable direct ByteBuffer. The regions must
/// not alias. The output is scratch, not yet committed to a packet.
#[export_name = "Java_ro_oxihybrid_rustchunk_NativeWords_encodeArray"]
pub unsafe extern "C" fn rustchunk_encode_array(
    env: JniEnv, _clazz: JObject, array: JObject, output: JObject,
) -> i32 {
    if env.is_null() || array.is_null() || output.is_null() { return ERR_BAD_BUFFER; }
    let (dst, cap) = match direct(env, output) { Some(v) => v, None => return ERR_BAD_BUFFER };
    let count = match jni_common::array_len(env, array) { Some(v) if v <= 8192 => v, _ => return ERR_LEN };
    let bytes = count * 8;
    if cap < bytes { return ERR_LEN; }
    // Pin helper reads the array length before opening the critical section.
    let pinned = match jni_common::pin_long_array(env, array) {
        Ok(v) => v,
        Err(e) => return e.code(),
    };
    let result = catch_unwind(AssertUnwindSafe(|| {
        let source = pinned.as_slice();
        let target = std::slice::from_raw_parts_mut(dst, bytes);
        crate::encode_words_be(source, target).map_or(ERR_LEN, |written| written as i32)
    })).unwrap_or(ERR_PANIC);
    drop(pinned);
    result
}
