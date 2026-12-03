//! The tests crate
//! This is only a test to call Rust code from C code

/// Just do a silly sum to excercise the Rust to C call
#[unsafe(no_mangle)]
pub extern "C" fn sum_from_rust(val1: i32, val2: i32) -> i32 {
    val1 + val2
}
