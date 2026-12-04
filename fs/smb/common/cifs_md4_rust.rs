//! Reimplementation of MD4 algorithm existent on cifs

use core::ptr;
use kernel::bindings;
use kernel::prelude::*;

#[export]
// #[inline(always)]
/// Initialize the md4_ctx structure
pub extern "C" fn cifs_md4_init_rust(mctx: *mut bindings::md4_ctx) -> core::ffi::c_int {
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
