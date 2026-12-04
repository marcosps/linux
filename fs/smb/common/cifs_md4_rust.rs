//! Reimplementation of MD4 algorithm existent on cifs

use core::ptr;
use kernel::bindings::{md4_ctx, MD4_BLOCK_WORDS, MD4_HASH_WORDS};
use kernel::prelude::*;

const BLOCK_WORDS: usize = MD4_BLOCK_WORDS as usize;
const HASH_WORDS: usize = MD4_HASH_WORDS as usize;

fn lshift(x: u32, s: u32) -> u32 {
    let tmp: u32 = x & 0xFFFFFFFF;
    ((tmp << s) & 0xFFFFFFFF) | (tmp >> (32 - s))
}

fn f(x: u32, y: u32, z: u32) -> u32 {
    (x & y) | ((!x) & z)
}

fn g(x: u32, y: u32, z: u32) -> u32 {
    (x & y) | (x & z) | (y & z)
}

fn h(x: u32, y: u32, z: u32) -> u32 {
    return x ^ y ^ z;
}

// The macros below can overflow and wrap around u32, so use wrapping_add
macro_rules! round1 {
    ($a:expr, $b:expr, $c:expr, $d:expr, $k:expr, $s:expr) => {{
        $a = lshift($a.wrapping_add(f($b, $c, $d)).wrapping_add($k), $s);
    }};
}

macro_rules! round2 {
    ($a:expr, $b:expr, $c:expr, $d:expr, $k:expr, $s:expr) => {{
        $a = lshift(
            $a.wrapping_add(g($b, $c, $d))
                .wrapping_add($k)
                .wrapping_add(0x5A827999),
            $s,
        );
    }};
}

macro_rules! round3 {
    ($a:expr, $b:expr, $c:expr, $d:expr, $k:expr, $s:expr) => {{
        $a = lshift(
            $a.wrapping_add(h($b, $c, $d))
                .wrapping_add($k)
                .wrapping_add(0x6ED9EBA1),
            $s,
        );
    }};
}

#[export]
/// Apply the necessary transformations to the code
pub extern "C" fn md4_transform_rust(hash: *mut u32, block: *const u32) {
    let hash_words: &mut [u32; HASH_WORDS] = unsafe { &mut *hash.cast::<[u32; HASH_WORDS]>() };

    let in_words: &[u32; BLOCK_WORDS] = unsafe { &*block.cast::<[u32; BLOCK_WORDS]>() };

    let mut a: u32 = hash_words[0];
    let mut b: u32 = hash_words[1];
    let mut c: u32 = hash_words[2];
    let mut d: u32 = hash_words[3];

    round1!(a, b, c, d, in_words[0], 3);
    round1!(d, a, b, c, in_words[1], 7);
    round1!(c, d, a, b, in_words[2], 11);
    round1!(b, c, d, a, in_words[3], 19);
    round1!(a, b, c, d, in_words[4], 3);
    round1!(d, a, b, c, in_words[5], 7);
    round1!(c, d, a, b, in_words[6], 11);
    round1!(b, c, d, a, in_words[7], 19);
    round1!(a, b, c, d, in_words[8], 3);
    round1!(d, a, b, c, in_words[9], 7);
    round1!(c, d, a, b, in_words[10], 11);
    round1!(b, c, d, a, in_words[11], 19);
    round1!(a, b, c, d, in_words[12], 3);
    round1!(d, a, b, c, in_words[13], 7);
    round1!(c, d, a, b, in_words[14], 11);
    round1!(b, c, d, a, in_words[15], 19);

    round2!(a, b, c, d, in_words[0], 3);
    round2!(d, a, b, c, in_words[4], 5);
    round2!(c, d, a, b, in_words[8], 9);
    round2!(b, c, d, a, in_words[12], 13);
    round2!(a, b, c, d, in_words[1], 3);
    round2!(d, a, b, c, in_words[5], 5);
    round2!(c, d, a, b, in_words[9], 9);
    round2!(b, c, d, a, in_words[13], 13);
    round2!(a, b, c, d, in_words[2], 3);
    round2!(d, a, b, c, in_words[6], 5);
    round2!(c, d, a, b, in_words[10], 9);
    round2!(b, c, d, a, in_words[14], 13);
    round2!(a, b, c, d, in_words[3], 3);
    round2!(d, a, b, c, in_words[7], 5);
    round2!(c, d, a, b, in_words[11], 9);
    round2!(b, c, d, a, in_words[15], 13);

    round3!(a, b, c, d, in_words[0], 3);
    round3!(d, a, b, c, in_words[8], 9);
    round3!(c, d, a, b, in_words[4], 11);
    round3!(b, c, d, a, in_words[12], 15);
    round3!(a, b, c, d, in_words[2], 3);
    round3!(d, a, b, c, in_words[10], 9);
    round3!(c, d, a, b, in_words[6], 11);
    round3!(b, c, d, a, in_words[14], 15);
    round3!(a, b, c, d, in_words[1], 3);
    round3!(d, a, b, c, in_words[9], 9);
    round3!(c, d, a, b, in_words[5], 11);
    round3!(b, c, d, a, in_words[13], 15);
    round3!(a, b, c, d, in_words[3], 3);
    round3!(d, a, b, c, in_words[11], 9);
    round3!(c, d, a, b, in_words[7], 11);
    round3!(b, c, d, a, in_words[15], 15);

    // Can overflow, annotating as such
    hash_words[0] = hash_words[0].wrapping_add(a);
    hash_words[1] = hash_words[1].wrapping_add(b);
    hash_words[2] = hash_words[2].wrapping_add(c);
    hash_words[3] = hash_words[3].wrapping_add(d);
}

fn le32_to_cpu_slice(words: &mut [u32]) {
    for word in words.iter_mut() {
        *word = u32::from_le(*word);
    }
}

fn le32_to_cpu_array(buf: *mut u32, len: usize) {
    if buf.is_null() || len == 0 {
        return;
    }

    let words = unsafe { core::slice::from_raw_parts_mut(buf, len) };
    le32_to_cpu_slice(words);
}

#[export]
/// Helper to handle the endianess of md4 context before transforming
pub extern "C" fn md4_transform_helper_rust(mctx: *mut md4_ctx) {
    unsafe {
        le32_to_cpu_array((*mctx).block.as_mut_ptr(), (*mctx).block.len());
        md4_transform_rust((*mctx).hash.as_mut_ptr(), (*mctx).block.as_mut_ptr());
    }
}

#[export]
// #[inline(always)]
/// Initialize the md4_ctx structure
pub extern "C" fn cifs_md4_init_rust(mctx: *mut md4_ctx) -> core::ffi::c_int {
    // Should not happen: the caller uses a stack allocated variable when calling
    // this function
    if mctx.is_null() {
        return 0;
    }

    // SAFETY: Same as above, the caller uses a stack allocated variable
    unsafe {
        ptr::write_bytes(mctx, 0, 1);
        (*mctx).hash[0] = 0x67452301;
        (*mctx).hash[1] = 0xefcdab89;
        (*mctx).hash[2] = 0x98badcfe;
        (*mctx).hash[3] = 0x10325476;
        (*mctx).byte_count = 0;
    }

    // to match the C version
    0
}
